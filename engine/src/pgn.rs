use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;

use crate::types::{GameState, GameMetadata, Game, HistoryEntry};
use crate::san::{parse_san, move_to_san};
use crate::makemove::apply_move;

pub fn extract_pgn_from_md(text: &str) -> Option<String> {
    // Try ```chess block (Chesser plugin format)
    let start_marker = "```chess\n";
    let end_marker = "\n```";
    let start = text.find(start_marker)? + start_marker.len();
    let rest = &text[start..];
    let end = rest.find(end_marker)?;
    let block = &rest[..end];

    // Check for YAML pgn: | format
    if let Some(pgn_start) = block.find("pgn: |") {
        let after_key = &block[pgn_start + "pgn: |".len()..];
        // Dedent: each line is indented by 2+ spaces
        let lines: Vec<&str> = after_key
            .lines()
            .filter(|l| !l.trim().is_empty() || l.starts_with("  "))
            .map(|l| l.strip_prefix("  ").unwrap_or(l))
            .collect();
        Some(lines.join("\n").trim().to_string())
    } else {
        // Fallback: treat entire block as PGN
        Some(block.to_string())
    }
}

pub fn wrap_pgn_in_md(pgn: &str) -> String {
    let indented: String = pgn
        .trim_end()
        .lines()
        .map(|l| format!("  {}", l))
        .collect::<Vec<_>>()
        .join("\n");
    format!("```chess\npgn: |\n{}\n```\n", indented)
}

pub fn comments_to_search_text(comments: &HashMap<usize, String>) -> String {
    let mut plies: Vec<usize> = comments.keys().copied().collect();
    plies.sort();
    plies.iter()
        .map(|p| comments[p].as_str())
        .collect::<Vec<&str>>()
        .join(" ")
}

pub fn parse_pgn(text: &str, initial_state: &GameState) -> Result<(GameMetadata, Vec<HistoryEntry>, HashMap<usize, String>), String> {
    let mut metadata = GameMetadata::default();
    let mut lines = text.lines().peekable();
    let mut header_notes = String::new();

    // Parse tag pairs
    while let Some(line) = lines.peek() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let inner = &line[1..line.len()-1];
            if let Some(space_pos) = inner.find(' ') {
                let key = &inner[..space_pos];
                let value = inner[space_pos+1..].trim().trim_matches('"');
                match key {
                    "Event" => metadata.event = value.to_string(),
                    "Site" => metadata.site = value.to_string(),
                    "Date" => metadata.date = value.to_string(),
                    "Round" => metadata.round = value.to_string(),
                    "White" => metadata.white = value.to_string(),
                    "Black" => metadata.black = value.to_string(),
                    "Result" => metadata.result = value.to_string(),
                    "Title" => metadata.title = value.to_string(),
                    "Notes" | "Description" => header_notes = value.replace("\\n", "\n"),
                    _ => {}
                }
            }
            lines.next();
        } else if line.is_empty() {
            lines.next();
        } else {
            break;
        }
    }

    // Collect remaining lines as movetext
    let movetext: String = lines.collect::<Vec<&str>>().join(" ");

    // State machine tokenizer that handles {comments}
    let mut comments: HashMap<usize, String> = HashMap::new();
    let mut current_ply: usize = 0;
    let mut history = Vec::new();
    let mut state = initial_state.clone();

    let chars: Vec<char> = movetext.chars().collect();
    let mut i = 0;
    let mut has_inline_comments = false;

    while i < chars.len() {
        let ch = chars[i];

        if ch == '{' {
            // Enter comment mode
            i += 1;
            let mut comment = String::new();
            while i < chars.len() && chars[i] != '}' {
                comment.push(chars[i]);
                i += 1;
            }
            if i < chars.len() { i += 1; } // skip '}'
            let comment = comment.trim().to_string();
            if !comment.is_empty() {
                has_inline_comments = true;
                comments.insert(current_ply, comment);
            }
        } else if ch.is_whitespace() {
            i += 1;
        } else {
            // Collect a token
            let mut token = String::new();
            while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '{' {
                token.push(chars[i]);
                i += 1;
            }

            // Skip move numbers like "1." or "1..."
            if token.ends_with('.') || token.chars().all(|c| c.is_ascii_digit() || c == '.') {
                continue;
            }
            // Skip result markers
            if token == "1-0" || token == "0-1" || token == "1/2-1/2" || token == "*" {
                continue;
            }
            if token.is_empty() {
                continue;
            }

            // Parse SAN move
            let mv = parse_san(&state, &token)
                .ok_or_else(|| format!("invalid SAN move: {}", token))?;
            let san = move_to_san(&state, &mv);
            state = apply_move(&state, &mv);
            history.push(HistoryEntry { mv, san });
            current_ply += 1;
        }
    }

    // Backward compat: if no inline {comments} found but header Notes/Description exists,
    // put it into comments[0]
    if !has_inline_comments && !header_notes.is_empty() {
        comments.insert(0, header_notes.clone());
    }

    // Set metadata.notes as search index (all comments joined)
    metadata.notes = comments_to_search_text(&comments);

    Ok((metadata, history, comments))
}

pub fn game_to_pgn(game: &Game) -> String {
    let mut pgn = String::new();
    let m = &game.metadata;

    // Seven tag roster
    pgn.push_str(&format!("[Event \"{}\"]\n", m.event));
    pgn.push_str(&format!("[Site \"{}\"]\n", m.site));
    pgn.push_str(&format!("[Date \"{}\"]\n", m.date));
    pgn.push_str(&format!("[Round \"{}\"]\n", m.round));
    pgn.push_str(&format!("[White \"{}\"]\n", m.white));
    pgn.push_str(&format!("[Black \"{}\"]\n", m.black));
    pgn.push_str(&format!("[Result \"{}\"]\n", m.result));

    // Custom tags
    if !m.title.is_empty() {
        pgn.push_str(&format!("[Title \"{}\"]\n", m.title));
    }

    // Notes header = search index (all comments joined, no move notation)
    let search_text = comments_to_search_text(&game.comments);
    if !search_text.is_empty() {
        pgn.push_str(&format!("[Notes \"{}\"]\n", search_text.replace('\n', "\\n")));
    }

    pgn.push('\n');

    // Initial comment (ply 0) before first move
    if let Some(comment) = game.comments.get(&0) {
        let sanitized = comment.replace('\n', " ");
        pgn.push_str(&format!("{{{}}}", sanitized));
        if !game.history.is_empty() {
            pgn.push(' ');
        }
    }

    // Movetext with inline comments
    let mut line_len = 0;
    // If we wrote an initial comment, estimate the line length
    if game.comments.contains_key(&0) {
        // Reset since we might have written the comment
        line_len = 0;
    }

    for (i, entry) in game.history.iter().enumerate() {
        let token = if i % 2 == 0 {
            format!("{}. {}", i / 2 + 1, entry.san)
        } else {
            entry.san.clone()
        };

        if line_len > 0 && line_len + 1 + token.len() > 80 {
            pgn.push('\n');
            line_len = 0;
        }

        if line_len > 0 {
            pgn.push(' ');
            line_len += 1;
        }

        pgn.push_str(&token);
        line_len += token.len();

        // Write comment for ply i+1 (after this move)
        let ply = i + 1;
        if let Some(comment) = game.comments.get(&ply) {
            let sanitized = comment.replace('\n', " ");
            let comment_str = format!(" {{{}}}", sanitized);
            pgn.push_str(&comment_str);
            line_len += comment_str.len();
        }
    }

    // Append result
    if !game.history.is_empty() || game.comments.contains_key(&0) {
        if line_len + 1 + m.result.len() > 80 {
            pgn.push('\n');
        } else {
            pgn.push(' ');
        }
    }
    pgn.push_str(&m.result);
    pgn.push('\n');

    pgn
}

pub fn games_dir_path() -> PathBuf {
    dirs_or_default()
}

fn games_dir() -> PathBuf {
    let dir = dirs_or_default();
    fs::create_dir_all(&dir).ok();
    dir
}

fn read_config_games_dir() -> Option<PathBuf> {
    // Look for config.toml next to the executable, then in the repo root
    let candidates = [
        // Repo root (typical dev layout: engine/src/pgn.rs -> ../../config.toml)
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../config.toml"),
    ];
    for path in &candidates {
        if let Ok(content) = fs::read_to_string(path) {
            for line in content.lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("games_dir") {
                    let rest = rest.trim().strip_prefix('=')?.trim();
                    let value = rest.trim_matches('"');
                    if !value.is_empty() {
                        return Some(PathBuf::from(value));
                    }
                }
            }
        }
    }
    None
}

fn dirs_or_default() -> PathBuf {
    if let Some(dir) = std::env::var_os("CHESS_GAMES_DIR") {
        PathBuf::from(dir)
    } else if let Some(dir) = read_config_games_dir() {
        dir
    } else if let Some(data_dir) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(data_dir).join("chess/games")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".local/share/chess/games")
    } else {
        PathBuf::from(".chess/games")
    }
}

fn parse_pgn_headers(text: &str) -> GameMetadata {
    let mut metadata = GameMetadata::default();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let inner = &line[1..line.len()-1];
            if let Some(space_pos) = inner.find(' ') {
                let key = &inner[..space_pos];
                let value = inner[space_pos+1..].trim().trim_matches('"');
                match key {
                    "Event" => metadata.event = value.to_string(),
                    "Site" => metadata.site = value.to_string(),
                    "Date" => metadata.date = value.to_string(),
                    "Round" => metadata.round = value.to_string(),
                    "White" => metadata.white = value.to_string(),
                    "Black" => metadata.black = value.to_string(),
                    "Result" => metadata.result = value.to_string(),
                    "Title" => metadata.title = value.to_string(),
                    "Notes" | "Description" => metadata.notes = value.replace("\\n", "\n"),
                    _ => {}
                }
            }
        } else if line.is_empty() {
            break; // Stop at first empty line (end of headers)
        }
    }
    metadata
}

pub fn list_game_files(dir: &Path) -> Vec<(PathBuf, GameMetadata)> {
    let mut results = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return results,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|e| e.to_str());
        match ext {
            Some("pgn") => {
                if let Ok(content) = fs::read_to_string(&path) {
                    let meta = parse_pgn_headers(&content);
                    results.push((path, meta));
                }
            }
            Some("md") => {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Some(pgn_text) = extract_pgn_from_md(&content) {
                        let meta = parse_pgn_headers(&pgn_text);
                        results.push((path, meta));
                    }
                }
            }
            _ => {}
        }
    }
    results.sort_by(|a, b| a.0.cmp(&b.0));
    results
}

pub fn fuzzy_score(query: &str, text: &str) -> Option<u32> {
    let query_lower = query.to_lowercase();
    let text_lower = text.to_lowercase();
    // Substring match scores highest
    if text_lower.contains(&query_lower) {
        return Some(100);
    }
    // Fuzzy: all query chars appear in order
    let mut text_chars = text_lower.chars();
    for qc in query_lower.chars() {
        if text_chars.find(|&tc| tc == qc).is_none() {
            return None;
        }
    }
    Some(50)
}

fn slugify(s: &str) -> String {
    let slug: String = s
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    // Collapse consecutive hyphens and trim leading/trailing hyphens
    let mut result = String::new();
    for ch in slug.chars() {
        if ch == '-' {
            if !result.is_empty() && !result.ends_with('-') {
                result.push('-');
            }
        } else {
            result.push(ch);
        }
    }
    result.trim_end_matches('-').to_string()
}

pub fn save_game(game: &Game, filename: Option<&str>) -> Result<PathBuf, String> {
    let dir = games_dir();
    let path = if let Some(name) = filename {
        let name = if name.ends_with(".md") || name.ends_with(".pgn") {
            name.to_string()
        } else {
            format!("{}.md", name)
        };
        dir.join(name)
    } else {
        // Try to slugify the title for a meaningful filename
        let slug = slugify(&game.metadata.title);
        if !slug.is_empty() {
            dir.join(format!("{}.md", slug))
        } else {
            // Fall back to timestamp
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            dir.join(format!("game_{}.md", timestamp))
        }
    };

    let pgn = game_to_pgn(game);
    let content = if path.extension().and_then(|e| e.to_str()) == Some("md") {
        wrap_pgn_in_md(&pgn)
    } else {
        pgn
    };
    fs::write(&path, &content).map_err(|e| format!("failed to write: {}", e))?;
    Ok(path)
}

pub fn load_game(filepath: &Path) -> Result<Game, String> {
    let content = fs::read_to_string(filepath)
        .map_err(|e| format!("failed to read: {}", e))?;
    let pgn_text = if filepath.extension().and_then(|e| e.to_str()) == Some("md") {
        extract_pgn_from_md(&content)
            .ok_or_else(|| "no chesser block found in markdown file".to_string())?
    } else {
        content
    };
    let initial_state = GameState::new();
    let (metadata, history, comments) = parse_pgn(&pgn_text, &initial_state)?;
    let current_index = history.len();
    Ok(Game {
        initial_state,
        history,
        current_index,
        metadata,
        comments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_pgn_from_md() {
        let md = "```chess\npgn: |\n  [Event \"Test\"]\n  \n  1. e4 e5 *\n```\n";
        let pgn = extract_pgn_from_md(md).unwrap();
        assert_eq!(pgn, "[Event \"Test\"]\n\n1. e4 e5 *");
    }

    #[test]
    fn test_extract_pgn_from_md_no_block() {
        assert!(extract_pgn_from_md("just some text").is_none());
        assert!(extract_pgn_from_md("```python\nprint('hi')\n```").is_none());
    }

    #[test]
    fn test_wrap_pgn_in_md() {
        let pgn = "[Event \"Test\"]\n\n1. e4 e5 *\n";
        let md = wrap_pgn_in_md(pgn);
        assert!(md.starts_with("```chess\npgn: |\n"));
        assert!(md.contains("  [Event \"Test\"]"));
        assert!(md.contains("  1. e4 e5 *"));
        assert!(md.ends_with("\n```\n"));
    }

    #[test]
    fn test_md_roundtrip() {
        let pgn = "[Event \"Test\"]\n\n1. e4 e5 *";
        let md = wrap_pgn_in_md(pgn);
        let extracted = extract_pgn_from_md(&md).unwrap();
        assert_eq!(extracted, pgn);
    }

    #[test]
    fn test_save_load_md_roundtrip() {
        let dir = std::env::temp_dir().join("chess_test_md_roundtrip");
        fs::create_dir_all(&dir).ok();

        let state = GameState::new();
        let pgn_input = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 *\n";
        let (metadata, history, comments) = parse_pgn(pgn_input, &state).unwrap();
        let game = Game {
            initial_state: state,
            history,
            current_index: 2,
            metadata,
            comments,
        };

        let path = dir.join("test.md");
        let pgn = game_to_pgn(&game);
        let content = wrap_pgn_in_md(&pgn);
        fs::write(&path, &content).unwrap();

        let loaded = load_game(&path).unwrap();
        assert_eq!(loaded.history.len(), 2);
        assert_eq!(loaded.history[0].san, "e4");
        assert_eq!(loaded.history[1].san, "e5");

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_list_game_files_both_extensions() {
        let dir = std::env::temp_dir().join("chess_test_list_both");
        fs::create_dir_all(&dir).ok();

        let pgn = "[Event \"PGN Game\"]\n[Site \"?\"]\n[Date \"?\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 *\n";
        fs::write(dir.join("game1.pgn"), pgn).unwrap();

        let md = wrap_pgn_in_md("[Event \"MD Game\"]\n[Site \"?\"]\n[Date \"?\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. d4 *");
        fs::write(dir.join("game2.md"), md).unwrap();

        let results = list_game_files(&dir);
        assert_eq!(results.len(), 2);
        let events: Vec<&str> = results.iter().map(|(_, m)| m.event.as_str()).collect();
        assert!(events.contains(&"PGN Game"));
        assert!(events.contains(&"MD Game"));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_parse_pgn_simple() {
        let pgn = r#"[Event "Test"]
[Site "Home"]
[Date "2024.01.01"]
[Round "1"]
[White "Player1"]
[Black "Player2"]
[Result "*"]

1. e4 e5 2. Nf3 Nc6 *
"#;
        let state = GameState::new();
        let (meta, history, comments) = parse_pgn(pgn, &state).unwrap();
        assert_eq!(meta.event, "Test");
        assert_eq!(meta.white, "Player1");
        assert_eq!(history.len(), 4);
        assert_eq!(history[0].san, "e4");
        assert_eq!(history[1].san, "e5");
        assert_eq!(history[2].san, "Nf3");
        assert_eq!(history[3].san, "Nc6");
        assert!(comments.is_empty());
    }

    #[test]
    fn test_parse_pgn_with_comments() {
        let pgn = r#"[Event "?"]
[Site "?"]
[Date "????.??.??"]
[Round "?"]
[White "?"]
[Black "?"]
[Result "*"]

{Starting comment} 1. e4 {Good opening} e5 2. Nf3 {Developing knight} Nc6 *
"#;
        let state = GameState::new();
        let (_, history, comments) = parse_pgn(pgn, &state).unwrap();
        assert_eq!(history.len(), 4);
        assert_eq!(comments.get(&0).unwrap(), "Starting comment");
        assert_eq!(comments.get(&1).unwrap(), "Good opening");
        assert_eq!(comments.get(&3).unwrap(), "Developing knight");
        assert!(comments.get(&2).is_none());
        assert!(comments.get(&4).is_none());
    }

    #[test]
    fn test_parse_pgn_no_comments() {
        let pgn = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 *\n";
        let state = GameState::new();
        let (_, _, comments) = parse_pgn(pgn, &state).unwrap();
        assert!(comments.is_empty());
    }

    #[test]
    fn test_parse_pgn_old_notes_header() {
        let pgn = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n[Notes \"Some old notes\"]\n\n1. e4 e5 *\n";
        let state = GameState::new();
        let (_, _, comments) = parse_pgn(pgn, &state).unwrap();
        assert_eq!(comments.get(&0).unwrap(), "Some old notes");
    }

    #[test]
    fn test_parse_pgn_old_description_header() {
        let pgn = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n[Description \"Old desc\"]\n\n1. e4 *\n";
        let state = GameState::new();
        let (_, _, comments) = parse_pgn(pgn, &state).unwrap();
        assert_eq!(comments.get(&0).unwrap(), "Old desc");
    }

    #[test]
    fn test_game_to_pgn_with_comments() {
        let state = GameState::new();
        let pgn_input = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";
        let (metadata, history, _) = parse_pgn(pgn_input, &state).unwrap();
        let mut comments = HashMap::new();
        comments.insert(0, "Start".to_string());
        comments.insert(1, "King pawn".to_string());
        comments.insert(3, "Knight out".to_string());
        let game = Game {
            initial_state: state,
            history,
            current_index: 4,
            metadata,
            comments,
        };
        let output = game_to_pgn(&game);
        assert!(output.contains("{Start}"));
        assert!(output.contains("1. e4 {King pawn}"));
        assert!(output.contains("2. Nf3 {Knight out}"));
        assert!(output.contains("[Notes \""));
    }

    #[test]
    fn test_pgn_comment_roundtrip() {
        let state = GameState::new();
        let pgn_input = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n{Initial} 1. e4 {After e4} e5 2. Nf3 Nc6 *\n";
        let (metadata, history, comments) = parse_pgn(pgn_input, &state).unwrap();
        assert_eq!(comments.get(&0).unwrap(), "Initial");
        assert_eq!(comments.get(&1).unwrap(), "After e4");

        let game = Game {
            initial_state: state.clone(),
            history,
            current_index: 4,
            metadata,
            comments,
        };
        let output = game_to_pgn(&game);

        // Re-parse and verify comments survived
        let (_, _, comments2) = parse_pgn(&output, &state).unwrap();
        assert_eq!(comments2.get(&0).unwrap(), "Initial");
        assert_eq!(comments2.get(&1).unwrap(), "After e4");
    }

    #[test]
    fn test_notes_header_has_comment_text_only() {
        let state = GameState::new();
        let pgn_input = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 *\n";
        let (metadata, history, _) = parse_pgn(pgn_input, &state).unwrap();
        let mut comments = HashMap::new();
        comments.insert(1, "good move".to_string());
        comments.insert(2, "solid reply".to_string());
        let game = Game {
            initial_state: state,
            history,
            current_index: 2,
            metadata,
            comments,
        };
        let output = game_to_pgn(&game);
        // Notes header should contain comment text, not SAN
        assert!(output.contains("[Notes \"good move solid reply\"]"));
        // Should not contain move notation in Notes
        assert!(!output.contains("[Notes \"e4"));
    }

    #[test]
    fn test_game_to_pgn_no_comments() {
        let pgn_input = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";
        let state = GameState::new();
        let (metadata, history, comments) = parse_pgn(pgn_input, &state).unwrap();
        let game = Game {
            initial_state: state,
            history,
            current_index: 4,
            metadata,
            comments,
        };
        let output = game_to_pgn(&game);
        assert!(output.contains("[Event \"?\"]"));
        assert!(output.contains("1. e4 e5 2. Nf3 Nc6"));
        assert!(!output.contains("[Notes"));
        assert!(!output.contains("{"));
    }

    #[test]
    fn test_pgn_roundtrip() {
        let state = GameState::new();
        let pgn = "[Event \"?\"]\n[Site \"?\"]\n[Date \"????.??.??\"]\n[Round \"?\"]\n[White \"?\"]\n[Black \"?\"]\n[Result \"*\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";
        let (metadata, history, comments) = parse_pgn(pgn, &state).unwrap();
        let game = Game {
            initial_state: state,
            history,
            current_index: 4,
            metadata,
            comments,
        };
        let output = game_to_pgn(&game);
        assert_eq!(output, pgn);
    }

    #[test]
    fn test_fuzzy_score_substring() {
        assert_eq!(fuzzy_score("test", "This is a test game"), Some(100));
        assert_eq!(fuzzy_score("TEST", "this is a test game"), Some(100));
        assert_eq!(fuzzy_score("xyz", "test game"), None);
    }

    #[test]
    fn test_fuzzy_score_chars_in_order() {
        assert_eq!(fuzzy_score("tg", "test game"), Some(50));
        assert_eq!(fuzzy_score("eg", "test game"), Some(50));
        assert_eq!(fuzzy_score("gt", "test game"), None); // wrong order
    }

    #[test]
    fn test_parse_pgn_headers_only() {
        let text = "[Event \"Rapid\"]\n[Title \"My Game\"]\n\n1. e4 e5";
        let meta = parse_pgn_headers(text);
        assert_eq!(meta.event, "Rapid");
        assert_eq!(meta.title, "My Game");
    }

    #[test]
    fn test_slugify() {
        assert_eq!(slugify("Kasparov vs Deep Blue"), "kasparov-vs-deep-blue");
        assert_eq!(slugify("Game #1 — Test!"), "game-1-test");
        assert_eq!(slugify("  spaces  "), "spaces");
        assert_eq!(slugify(""), "");
        assert_eq!(slugify("---"), "");
    }

    #[test]
    fn test_comments_to_search_text() {
        let mut comments = HashMap::new();
        comments.insert(0, "hello".to_string());
        comments.insert(3, "world".to_string());
        comments.insert(1, "there".to_string());
        let text = comments_to_search_text(&comments);
        assert_eq!(text, "hello there world");
    }
}
