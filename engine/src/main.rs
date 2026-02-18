#![allow(dead_code)]

mod display;
mod fen;
mod types;
mod movegen;
mod makemove;
mod san;
mod pgn;

use std::io::{self, BufRead, Write};
use types::{GameState, Piece, Move, Game, HistoryEntry};
use fen::{parse_fen, gamestate_to_fen, square_name_to_index, index_to_square_name};
use movegen::{legal_moves, is_square_attacked};
use san::move_to_san;
use pgn::comments_to_search_text;

fn move_to_long_algebraic(mv: &Move) -> String {
    let mut s = format!("{}{}", index_to_square_name(mv.from), index_to_square_name(mv.to));
    if let Some(promo) = mv.promotion {
        s.push(match promo {
            Piece::Queen => 'q',
            Piece::Rook => 'r',
            Piece::Bishop => 'b',
            Piece::Knight => 'n',
            _ => unreachable!(),
        });
    }
    s
}

fn parse_long_algebraic(s: &str) -> Option<(usize, usize, Option<Piece>)> {
    if s.len() < 4 { return None; }
    let from = square_name_to_index(&s[0..2])?;
    let to = square_name_to_index(&s[2..4])?;
    let promotion = if s.len() > 4 {
        Some(match s.as_bytes()[4] {
            b'q' => Piece::Queen,
            b'r' => Piece::Rook,
            b'b' => Piece::Bishop,
            b'n' => Piece::Knight,
            _ => return None,
        })
    } else {
        None
    };
    Some((from, to, promotion))
}

fn find_king(board: &types::Board, color: types::Color) -> usize {
    (0..64)
        .find(|&i| board[i] == Some((color, Piece::King)))
        .expect("king must be on the board")
}

fn get_status(state: &GameState) -> &'static str {
    let moves = legal_moves(state);
    if !moves.is_empty() {
        return "playing";
    }
    let king_sq = find_king(&state.board, state.side_to_move);
    if is_square_attacked(&state.board, king_sq, state.side_to_move.opponent()) {
        match state.side_to_move {
            types::Color::White => "checkmate black",
            types::Color::Black => "checkmate white",
        }
    } else {
        "stalemate"
    }
}

fn history_to_movetext(history: &[HistoryEntry]) -> String {
    let mut result = String::new();
    for (i, entry) in history.iter().enumerate() {
        if i % 2 == 0 {
            if !result.is_empty() { result.push(' '); }
            result.push_str(&format!("{}. {}", i / 2 + 1, entry.san));
        } else {
            result.push_str(&format!(" {}", entry.san));
        }
    }
    result
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut game = Game::new();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim().to_string();
        if line.is_empty() { continue; }

        let parts: Vec<&str> = line.splitn(3, ' ').collect();

        match parts[0] {
            "quit" => break,
            "position" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error").ok();
                    continue;
                }
                match parts[1] {
                    "startpos" => {
                        game = Game::new();
                        writeln!(stdout, "ok").ok();
                    }
                    "fen" => {
                        if parts.len() < 3 {
                            writeln!(stdout, "error").ok();
                        } else {
                            game = Game::from_state(parse_fen(parts[2]));
                            writeln!(stdout, "ok").ok();
                        }
                    }
                    _ => { writeln!(stdout, "error").ok(); }
                }
            }
            "fen" => {
                let state = game.current_state();
                writeln!(stdout, "{}", gamestate_to_fen(&state)).ok();
            }
            "legalmoves" => {
                let state = game.current_state();
                let moves = legal_moves(&state);
                let move_strs: Vec<String> = moves.iter().map(|m| move_to_long_algebraic(m)).collect();
                writeln!(stdout, "{}", move_strs.join(" ")).ok();
            }
            "move" => {
                if parts.len() < 2 {
                    writeln!(stdout, "illegal").ok();
                    continue;
                }
                let parsed = parse_long_algebraic(parts[1]);
                if let Some((from, to, promotion)) = parsed {
                    let state = game.current_state();
                    let moves = legal_moves(&state);
                    if let Some(mv) = moves.iter().find(|m| m.from == from && m.to == to && m.promotion == promotion) {
                        let san_str = move_to_san(&state, mv);
                        // Truncate future moves if we navigated back
                        if game.current_index < game.history.len() {
                            // Remove comments for truncated plies
                            for ply in (game.current_index + 1)..=game.history.len() {
                                game.comments.remove(&ply);
                            }
                        }
                        game.history.truncate(game.current_index);
                        game.history.push(HistoryEntry { mv: mv.clone(), san: san_str });
                        game.current_index += 1;
                        writeln!(stdout, "ok").ok();
                    } else {
                        writeln!(stdout, "illegal").ok();
                    }
                } else {
                    writeln!(stdout, "illegal").ok();
                }
            }
            "status" => {
                let state = game.current_state();
                writeln!(stdout, "{}", get_status(&state)).ok();
            }
            "incheck" => {
                let state = game.current_state();
                let king_sq = find_king(&state.board, state.side_to_move);
                if is_square_attacked(&state.board, king_sq, state.side_to_move.opponent()) {
                    writeln!(stdout, "{}", king_sq).ok();
                } else {
                    writeln!(stdout, "-1").ok();
                }
            }
            "history" => {
                writeln!(stdout, "{}", history_to_movetext(&game.history)).ok();
            }
            "historyindex" => {
                writeln!(stdout, "{} {}", game.current_index, game.history.len()).ok();
            }
            "goto" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error").ok();
                    continue;
                }
                if let Ok(n) = parts[1].parse::<usize>() {
                    if n <= game.history.len() {
                        game.current_index = n;
                        writeln!(stdout, "ok").ok();
                    } else {
                        writeln!(stdout, "error").ok();
                    }
                } else {
                    writeln!(stdout, "error").ok();
                }
            }
            "back" => {
                if game.current_index > 0 {
                    game.current_index -= 1;
                    writeln!(stdout, "ok").ok();
                } else {
                    writeln!(stdout, "error").ok();
                }
            }
            "forward" => {
                if game.current_index < game.history.len() {
                    game.current_index += 1;
                    writeln!(stdout, "ok").ok();
                } else {
                    writeln!(stdout, "error").ok();
                }
            }
            "savegame" => {
                // Regenerate search index before saving
                game.metadata.notes = comments_to_search_text(&game.comments);
                let filename = parts.get(1).copied();
                match pgn::save_game(&game, filename) {
                    Ok(path) => writeln!(stdout, "ok {}", path.display()).ok(),
                    Err(e) => writeln!(stdout, "error {}", e).ok(),
                };
            }
            "loadgame" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error missing filepath").ok();
                    continue;
                }
                let filepath = if parts.len() >= 3 {
                    // Rejoin parts 1 and 2 in case path had a space (splitn(3))
                    format!("{} {}", parts[1], parts[2])
                } else {
                    parts[1].to_string()
                };
                match pgn::load_game(std::path::Path::new(filepath.trim())) {
                    Ok(loaded) => {
                        game = loaded;
                        writeln!(stdout, "ok").ok();
                    }
                    Err(e) => { writeln!(stdout, "error {}", e).ok(); }
                }
            }
            "deletegame" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error missing filepath").ok();
                    stdout.flush().ok();
                    continue;
                }
                let filepath = if parts.len() >= 3 {
                    format!("{} {}", parts[1], parts[2])
                } else {
                    parts[1].to_string()
                };
                let path = std::path::Path::new(filepath.trim());
                match std::fs::remove_file(path) {
                    Ok(()) => { writeln!(stdout, "ok").ok(); }
                    Err(e) => { writeln!(stdout, "error {}", e).ok(); }
                }
            }
            "listgames" => {
                let dir = pgn::games_dir_path();
                let games = pgn::list_game_files(&dir);
                let entries: Vec<String> = games.iter()
                    .map(|(path, meta)| format!("{}\t{}\t{}",
                        path.display(),
                        meta.title.replace('|', " "),
                        meta.notes.replace('\n', "\\n").replace('|', " ")))
                    .collect();
                writeln!(stdout, "{}", entries.join("|")).ok();
            }
            "searchgames" => {
                let query = parts.get(1).copied().unwrap_or("");
                let dir = pgn::games_dir_path();
                let games = pgn::list_game_files(&dir);
                let mut scored: Vec<(u32, &std::path::PathBuf, &types::GameMetadata)> = games.iter()
                    .filter_map(|(path, meta)| {
                        if query.is_empty() {
                            return Some((0, path, meta));
                        }
                        let title_score = pgn::fuzzy_score(query, &meta.title).map(|s| s * 2);
                        let notes_score = pgn::fuzzy_score(query, &meta.notes);
                        let best = title_score.max(notes_score);
                        best.map(|s| (s, path, meta))
                    })
                    .collect();
                scored.sort_by(|a, b| b.0.cmp(&a.0));
                let entries: Vec<String> = scored.iter()
                    .map(|(_, path, meta)| format!("{}\t{}\t{}",
                        path.display(),
                        meta.title.replace('|', " "),
                        meta.notes.replace('\n', "\\n").replace('|', " ")))
                    .collect();
                writeln!(stdout, "{}", entries.join("|")).ok();
            }
            "setmeta" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error missing key").ok();
                    continue;
                }
                let key = parts[1];
                let value = parts.get(2).copied().unwrap_or("");
                match key.to_lowercase().as_str() {
                    "event" => game.metadata.event = value.to_string(),
                    "site" => game.metadata.site = value.to_string(),
                    "date" => game.metadata.date = value.to_string(),
                    "round" => game.metadata.round = value.to_string(),
                    "white" => game.metadata.white = value.to_string(),
                    "black" => game.metadata.black = value.to_string(),
                    "result" => game.metadata.result = value.to_string(),
                    "title" => game.metadata.title = value.to_string(),
                    _ => {
                        writeln!(stdout, "error unknown key").ok();
                        continue;
                    }
                }
                writeln!(stdout, "ok").ok();
            }
            "getmeta" => {
                let m = &game.metadata;
                let pairs = [
                    format!("event\t{}", m.event),
                    format!("site\t{}", m.site),
                    format!("date\t{}", m.date),
                    format!("round\t{}", m.round),
                    format!("white\t{}", m.white),
                    format!("black\t{}", m.black),
                    format!("result\t{}", m.result),
                    format!("title\t{}", m.title),
                ];
                writeln!(stdout, "{}", pairs.join("|")).ok();
            }
            "loadpgn" => {
                // PGN text with | as newline separators
                let pgn_encoded = if parts.len() >= 3 {
                    format!("{} {}", parts[1], parts[2])
                } else if parts.len() >= 2 {
                    parts[1].to_string()
                } else {
                    writeln!(stdout, "error missing pgn text").ok();
                    stdout.flush().ok();
                    continue;
                };
                let pgn_text = pgn_encoded.replace('|', "\n");
                let initial_state = GameState::new();
                match pgn::parse_pgn(&pgn_text, &initial_state) {
                    Ok((metadata, history, comments)) => {
                        let current_index = history.len();
                        game = Game {
                            initial_state,
                            history,
                            current_index,
                            metadata,
                            comments,
                        };
                        writeln!(stdout, "ok").ok();
                    }
                    Err(e) => { writeln!(stdout, "error {}", e).ok(); }
                }
            }
            "setcomment" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error missing ply").ok();
                    continue;
                }
                if let Ok(ply) = parts[1].parse::<usize>() {
                    let text = parts.get(2).copied().unwrap_or("");
                    let text = text.replace("\\n", "\n");
                    if text.is_empty() {
                        game.comments.remove(&ply);
                    } else {
                        game.comments.insert(ply, text);
                    }
                    // Regenerate search index
                    game.metadata.notes = comments_to_search_text(&game.comments);
                    writeln!(stdout, "ok").ok();
                } else {
                    writeln!(stdout, "error invalid ply").ok();
                }
            }
            "getcomment" => {
                if parts.len() < 2 {
                    writeln!(stdout, "error missing ply").ok();
                    continue;
                }
                if let Ok(ply) = parts[1].parse::<usize>() {
                    let text = game.comments.get(&ply).map(|s| s.as_str()).unwrap_or("");
                    writeln!(stdout, "{}", text.replace('\n', "\\n")).ok();
                } else {
                    writeln!(stdout, "error invalid ply").ok();
                }
            }
            "getcomments" => {
                let mut plies: Vec<usize> = game.comments.keys().copied().collect();
                plies.sort();
                let entries: Vec<String> = plies.iter()
                    .map(|&p| format!("{}\t{}", p, game.comments[&p].replace('\n', "\\n")))
                    .collect();
                writeln!(stdout, "{}", entries.join("\x1f")).ok();
            }
            "getpgn" => {
                let pgn_text = pgn::game_to_pgn(&game);
                // Replace newlines with | for single-line protocol
                writeln!(stdout, "{}", pgn_text.trim().replace('\n', "|")).ok();
            }
            _ => {
                writeln!(stdout, "error").ok();
            }
        }
        stdout.flush().ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_long_algebraic() {
        assert_eq!(parse_long_algebraic("e2e4"), Some((12, 28, None)));
        assert_eq!(parse_long_algebraic("e7e8q"), Some((52, 60, Some(Piece::Queen))));
        assert_eq!(parse_long_algebraic("ab"), None);
    }

    #[test]
    fn test_move_to_long_algebraic() {
        let mv = Move { from: 12, to: 28, promotion: None };
        assert_eq!(move_to_long_algebraic(&mv), "e2e4");
        let mv = Move { from: 52, to: 60, promotion: Some(Piece::Queen) };
        assert_eq!(move_to_long_algebraic(&mv), "e7e8q");
    }

    #[test]
    fn test_starting_position_status() {
        let state = GameState::new();
        assert_eq!(get_status(&state), "playing");
    }

    #[test]
    fn test_scholars_mate_checkmate() {
        let state = parse_fen("r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4");
        assert_eq!(get_status(&state), "checkmate white");
    }

    #[test]
    fn test_stalemate() {
        let state = parse_fen("k7/8/KQ6/8/8/8/8/8 b - - 0 1");
        assert_eq!(get_status(&state), "stalemate");
    }

    #[test]
    fn test_game_history() {
        let mut game = Game::new();
        let state = game.current_state();
        let moves = legal_moves(&state);
        // Play e2e4
        let mv = moves.iter().find(|m| m.from == 12 && m.to == 28).unwrap();
        let san_str = move_to_san(&state, mv);
        game.history.push(HistoryEntry { mv: mv.clone(), san: san_str });
        game.current_index = 1;

        assert_eq!(game.history.len(), 1);
        assert_eq!(game.history[0].san, "e4");
        assert_eq!(history_to_movetext(&game.history), "1. e4");

        // Play e7e5
        let state = game.current_state();
        let moves = legal_moves(&state);
        let mv = moves.iter().find(|m| m.from == 52 && m.to == 36).unwrap();
        let san_str = move_to_san(&state, mv);
        game.history.push(HistoryEntry { mv: mv.clone(), san: san_str });
        game.current_index = 2;

        assert_eq!(history_to_movetext(&game.history), "1. e4 e5");
    }

    #[test]
    fn test_game_navigation() {
        let mut game = Game::new();

        // Play e4, e5
        let state = game.current_state();
        let moves = legal_moves(&state);
        let mv = moves.iter().find(|m| m.from == 12 && m.to == 28).unwrap();
        game.history.push(HistoryEntry { mv: mv.clone(), san: move_to_san(&state, mv) });
        game.current_index = 1;

        let state = game.current_state();
        let moves = legal_moves(&state);
        let mv = moves.iter().find(|m| m.from == 52 && m.to == 36).unwrap();
        game.history.push(HistoryEntry { mv: mv.clone(), san: move_to_san(&state, mv) });
        game.current_index = 2;

        // Go back
        game.current_index = 1;
        let state = game.current_state();
        assert_eq!(state.side_to_move, types::Color::Black);

        // Go to start
        game.current_index = 0;
        let state = game.current_state();
        assert_eq!(state.side_to_move, types::Color::White);
        assert_eq!(gamestate_to_fen(&state), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    }

    #[test]
    fn test_game_truncate_on_new_move() {
        let mut game = Game::new();

        // Play e4, e5, Nf3
        for (from, to) in &[(12, 28), (52, 36), (6, 21)] {
            let state = game.current_state();
            let moves = legal_moves(&state);
            let mv = moves.iter().find(|m| m.from == *from && m.to == *to).unwrap();
            game.history.push(HistoryEntry { mv: mv.clone(), san: move_to_san(&state, mv) });
            game.current_index += 1;
        }
        assert_eq!(game.history.len(), 3);

        // Go back to after e4
        game.current_index = 1;

        // Play d3 instead
        game.history.truncate(game.current_index);
        let state = game.current_state();
        let moves = legal_moves(&state);
        let mv = moves.iter().find(|m| m.from == 52 && m.to == 44).unwrap(); // e7e6
        game.history.push(HistoryEntry { mv: mv.clone(), san: move_to_san(&state, mv) });
        game.current_index += 1;

        assert_eq!(game.history.len(), 2);
        assert_eq!(game.history[1].san, "e6");
    }
}
