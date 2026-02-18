use crate::types::{GameState, Move, Piece, Color};
use crate::movegen::{legal_moves, is_square_attacked};
use crate::makemove::apply_move;
use crate::fen::index_to_square_name;

fn piece_char(piece: Piece) -> Option<char> {
    match piece {
        Piece::King => Some('K'),
        Piece::Queen => Some('Q'),
        Piece::Rook => Some('R'),
        Piece::Bishop => Some('B'),
        Piece::Knight => Some('N'),
        Piece::Pawn => None,
    }
}

fn promotion_char(piece: Piece) -> char {
    match piece {
        Piece::Queen => 'Q',
        Piece::Rook => 'R',
        Piece::Bishop => 'B',
        Piece::Knight => 'N',
        _ => unreachable!(),
    }
}

fn find_king(board: &crate::types::Board, color: Color) -> usize {
    (0..64)
        .find(|&i| board[i] == Some((color, Piece::King)))
        .expect("king must be on the board")
}

pub fn move_to_san(state: &GameState, mv: &Move) -> String {
    let piece = state.board[mv.from].map(|(_, p)| p).expect("no piece at from square");
    let is_capture = state.board[mv.to].is_some()
        || (piece == Piece::Pawn && state.en_passant == Some(mv.to));

    // Castling
    if piece == Piece::King {
        let diff = mv.to as isize - mv.from as isize;
        if diff == 2 {
            let after = apply_move(state, mv);
            return format!("O-O{}", check_suffix(&after));
        }
        if diff == -2 {
            let after = apply_move(state, mv);
            return format!("O-O-O{}", check_suffix(&after));
        }
    }

    let mut san = String::new();

    if piece == Piece::Pawn {
        if is_capture {
            san.push((b'a' + (mv.from % 8) as u8) as char);
        }
    } else {
        san.push(piece_char(piece).unwrap());

        // Disambiguation: find other pieces of same type that can reach the same square
        let moves = legal_moves(state);
        let ambiguous: Vec<&Move> = moves.iter()
            .filter(|m| m.to == mv.to && m.from != mv.from
                && state.board[m.from] == state.board[mv.from])
            .collect();

        if !ambiguous.is_empty() {
            let from_file = mv.from % 8;
            let from_rank = mv.from / 8;
            let same_file = ambiguous.iter().any(|m| m.from % 8 == from_file);
            let same_rank = ambiguous.iter().any(|m| m.from / 8 == from_rank);

            if !same_file {
                san.push((b'a' + from_file as u8) as char);
            } else if !same_rank {
                san.push((b'1' + from_rank as u8) as char);
            } else {
                san.push((b'a' + from_file as u8) as char);
                san.push((b'1' + from_rank as u8) as char);
            }
        }
    }

    if is_capture {
        san.push('x');
    }

    // Destination square
    let dest = index_to_square_name(mv.to);
    san.push_str(&dest);

    // Promotion
    if let Some(promo) = mv.promotion {
        san.push('=');
        san.push(promotion_char(promo));
    }

    // Check/checkmate suffix
    let after = apply_move(state, mv);
    san.push_str(&check_suffix(&after));

    san
}

fn check_suffix(state: &GameState) -> &'static str {
    let king_sq = find_king(&state.board, state.side_to_move);
    if !is_square_attacked(&state.board, king_sq, state.side_to_move.opponent()) {
        return "";
    }
    // In check — is it checkmate?
    if legal_moves(state).is_empty() {
        "#"
    } else {
        "+"
    }
}

pub fn parse_san(state: &GameState, san: &str) -> Option<Move> {
    let moves = legal_moves(state);

    // Castling
    if san == "O-O" || san == "O-O+" || san == "O-O#" {
        let king_sq = find_king(&state.board, state.side_to_move);
        return moves.into_iter().find(|m| m.from == king_sq && m.to == king_sq + 2);
    }
    if san == "O-O-O" || san == "O-O-O+" || san == "O-O-O#" {
        let king_sq = find_king(&state.board, state.side_to_move);
        return moves.into_iter().find(|m| m.from == king_sq && m.to == king_sq.wrapping_sub(2));
    }

    // Strip check/checkmate suffix
    let s = san.trim_end_matches('#').trim_end_matches('+');

    // Parse promotion
    let (s, promotion) = if s.contains('=') {
        let parts: Vec<&str> = s.splitn(2, '=').collect();
        let promo = match parts[1].chars().next()? {
            'Q' => Piece::Queen,
            'R' => Piece::Rook,
            'B' => Piece::Bishop,
            'N' => Piece::Knight,
            _ => return None,
        };
        (parts[0], Some(promo))
    } else {
        (s, None)
    };

    // Strip capture marker
    let s = s.replace('x', "");

    let chars: Vec<char> = s.chars().collect();
    if chars.len() < 2 { return None; }

    // Destination is always the last two characters
    let dest_file = *chars.get(chars.len() - 2)?;
    let dest_rank = *chars.get(chars.len() - 1)?;
    if !('a'..='h').contains(&dest_file) || !('1'..='8').contains(&dest_rank) {
        return None;
    }
    let to = (dest_rank as usize - '1' as usize) * 8 + (dest_file as usize - 'a' as usize);

    // Determine piece type and disambiguation
    let prefix = &chars[..chars.len() - 2];

    let (target_piece, disambig_file, disambig_rank) = if prefix.is_empty() {
        // Pawn move (non-capture, no file prefix)
        (Piece::Pawn, None, None)
    } else if prefix[0].is_uppercase() {
        // Piece move
        let piece = match prefix[0] {
            'K' => Piece::King,
            'Q' => Piece::Queen,
            'R' => Piece::Rook,
            'B' => Piece::Bishop,
            'N' => Piece::Knight,
            _ => return None,
        };
        let mut d_file = None;
        let mut d_rank = None;
        for &c in &prefix[1..] {
            if ('a'..='h').contains(&c) {
                d_file = Some(c as usize - 'a' as usize);
            } else if ('1'..='8').contains(&c) {
                d_rank = Some(c as usize - '1' as usize);
            }
        }
        (piece, d_file, d_rank)
    } else if ('a'..='h').contains(&prefix[0]) {
        // Pawn capture with file prefix
        let d_file = Some(prefix[0] as usize - 'a' as usize);
        (Piece::Pawn, d_file, None)
    } else {
        return None;
    };

    // Find matching move
    moves.into_iter().find(|m| {
        if m.to != to { return false; }
        if m.promotion != promotion { return false; }
        let Some((_, p)) = state.board[m.from] else { return false };
        if p != target_piece { return false; }
        if let Some(f) = disambig_file {
            if m.from % 8 != f { return false; }
        }
        if let Some(r) = disambig_rank {
            if m.from / 8 != r { return false; }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fen::parse_fen;

    #[test]
    fn test_san_pawn_push() {
        let state = GameState::new();
        let mv = Move { from: 12, to: 28, promotion: None }; // e2e4
        assert_eq!(move_to_san(&state, &mv), "e4");
    }

    #[test]
    fn test_san_pawn_capture() {
        let state = parse_fen("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
        let mv = Move { from: 28, to: 35, promotion: None }; // e4xd5
        assert_eq!(move_to_san(&state, &mv), "exd5");
    }

    #[test]
    fn test_san_knight_move() {
        let state = GameState::new();
        let mv = Move { from: 6, to: 21, promotion: None }; // Ng1-f3
        assert_eq!(move_to_san(&state, &mv), "Nf3");
    }

    #[test]
    fn test_san_castling_kingside() {
        let state = parse_fen("r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4");
        let mv = Move { from: 4, to: 6, promotion: None };
        assert_eq!(move_to_san(&state, &mv), "O-O");
    }

    #[test]
    fn test_san_castling_queenside() {
        let state = parse_fen("r3kbnr/pppqpppp/2n5/3p1b2/3P1B2/2N5/PPPQPPPP/R3KBNR w KQkq - 6 5");
        let mv = Move { from: 4, to: 2, promotion: None };
        assert_eq!(move_to_san(&state, &mv), "O-O-O");
    }

    #[test]
    fn test_san_promotion() {
        let state = parse_fen("8/4P3/8/8/8/8/1k6/4K3 w - - 0 1");
        let mv = Move { from: 52, to: 60, promotion: Some(Piece::Queen) };
        assert_eq!(move_to_san(&state, &mv), "e8=Q");
    }

    #[test]
    fn test_san_rook_disambiguation_by_rank() {
        // Two white rooks on same file: a1(0) and a8(56), both can reach a4(24)
        let state = parse_fen("R7/8/8/8/8/8/6k1/R3K3 w - - 0 1");
        let mv = Move { from: 0, to: 24, promotion: None };
        assert_eq!(move_to_san(&state, &mv), "R1a4");
    }

    #[test]
    fn test_san_rook_disambiguation_by_file() {
        // Two white rooks on same rank: a1(0) and h1(7), king on e2
        // Both can reach d1(3)
        let state = parse_fen("4k3/8/8/8/8/8/4K3/R6R w - - 0 1");
        let mv = Move { from: 0, to: 3, promotion: None };
        assert_eq!(move_to_san(&state, &mv), "Rad1");
    }

    #[test]
    fn test_san_check() {
        // White queen gives check
        let state = parse_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
        let mv = Move { from: 3, to: 59, promotion: None }; // Qd1-d8
        let san = move_to_san(&state, &mv);
        assert_eq!(san, "Qd8+");
    }

    #[test]
    fn test_san_checkmate() {
        // Scholar's mate final move: Qf3xf7#
        let state = parse_fen("r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 2 3");
        let mv = Move { from: 21, to: 53, promotion: None }; // Qf3xf7
        let san = move_to_san(&state, &mv);
        assert_eq!(san, "Qxf7#");
    }

    #[test]
    fn test_parse_san_pawn_push() {
        let state = GameState::new();
        let mv = parse_san(&state, "e4").unwrap();
        assert_eq!(mv.from, 12);
        assert_eq!(mv.to, 28);
    }

    #[test]
    fn test_parse_san_knight() {
        let state = GameState::new();
        let mv = parse_san(&state, "Nf3").unwrap();
        assert_eq!(mv.from, 6); // g1
        assert_eq!(mv.to, 21); // f3
    }

    #[test]
    fn test_parse_san_castling() {
        let state = parse_fen("r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4");
        let mv = parse_san(&state, "O-O").unwrap();
        assert_eq!(mv.from, 4);
        assert_eq!(mv.to, 6);
    }

    #[test]
    fn test_parse_san_promotion() {
        let state = parse_fen("8/4P3/8/8/8/8/1k6/4K3 w - - 0 1");
        let mv = parse_san(&state, "e8=Q").unwrap();
        assert_eq!(mv.to, 60);
        assert_eq!(mv.promotion, Some(Piece::Queen));
    }

    #[test]
    fn test_parse_san_capture() {
        let state = parse_fen("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
        let mv = parse_san(&state, "exd5").unwrap();
        assert_eq!(mv.from, 28); // e4
        assert_eq!(mv.to, 35); // d5
    }

    #[test]
    fn test_san_roundtrip() {
        // Play a few moves and verify SAN roundtrips
        let state = GameState::new();
        let moves = legal_moves(&state);
        for mv in &moves {
            let san = move_to_san(&state, mv);
            let parsed = parse_san(&state, &san).expect(&format!("failed to parse SAN: {}", san));
            assert_eq!(parsed.from, mv.from, "from mismatch for {}", san);
            assert_eq!(parsed.to, mv.to, "to mismatch for {}", san);
            assert_eq!(parsed.promotion, mv.promotion, "promotion mismatch for {}", san);
        }
    }

    #[test]
    fn test_san_en_passant() {
        let state = parse_fen("rnbqkbnr/pppp1ppp/8/4pP2/8/8/PPPPP1PP/RNBQKBNR w KQkq e6 0 3");
        let mv = Move { from: 37, to: 44, promotion: None }; // f5xe6 e.p.
        let san = move_to_san(&state, &mv);
        assert_eq!(san, "fxe6");
    }
}
