use crate::types::{Square, Board, Move, Piece, Color, GameState};

pub fn make_move(board: &mut Board, mv: &Move, en_passant: Option<usize>) {
    let square: Square = board[mv.from];
    let Some((color, piece)) = square else { return };

    board[mv.to] = square;
    board[mv.from] = None;

    // En passant capture: pawn moves diagonally to an empty square (the EP square)
    if piece == Piece::Pawn {
        if let Some(ep_sq) = en_passant {
            if mv.to == ep_sq {
                // Remove the captured pawn (one rank behind the EP square)
                let captured_index = match color {
                    Color::White => ep_sq - 8,
                    Color::Black => ep_sq + 8,
                };
                board[captured_index] = None;
            }
        }
    }

    // Castling: king moves 2 squares — also move the rook
    if piece == Piece::King {
        let diff = mv.to as isize - mv.from as isize;
        if diff == 2 {
            // Kingside
            board[mv.from + 1] = board[mv.from + 3];
            board[mv.from + 3] = None;
        } else if diff == -2 {
            // Queenside
            board[mv.from - 1] = board[mv.from - 4];
            board[mv.from - 4] = None;
        }
    }

    if let Some(promoted_piece) = mv.promotion {
        board[mv.to] = Some((color, promoted_piece));
    }
}

pub fn apply_move(state: &GameState, mv: &Move) -> GameState {
    let mut new_state = state.clone();
    let piece = state.board[mv.from].map(|(_, p)| p);
    let is_capture = state.board[mv.to].is_some()
        || (piece == Some(Piece::Pawn) && state.en_passant == Some(mv.to));

    make_move(&mut new_state.board, mv, state.en_passant);

    // Set en passant square on double pawn push
    new_state.en_passant = None;
    if piece == Some(Piece::Pawn) {
        let diff = (mv.to as isize - mv.from as isize).unsigned_abs();
        if diff == 16 {
            // EP target is the square the pawn skipped over
            new_state.en_passant = Some((mv.from + mv.to) / 2);
        }
    }

    // Update castling rights
    // King moves revoke both sides
    if piece == Some(Piece::King) {
        match state.side_to_move {
            Color::White => { new_state.castling_rights[0] = false; new_state.castling_rights[1] = false; }
            Color::Black => { new_state.castling_rights[2] = false; new_state.castling_rights[3] = false; }
        }
    }
    // Rook moves or captures revoke that corner's right
    // White kingside rook = 7, queenside = 0, Black kingside = 63, queenside = 56
    for &(sq, idx) in &[(7, 0), (0, 1), (63, 2), (56, 3)] {
        if mv.from == sq || mv.to == sq {
            new_state.castling_rights[idx] = false;
        }
    }

    // Halfmove clock
    if piece == Some(Piece::Pawn) || is_capture {
        new_state.halfmove_clock = 0;
    } else {
        new_state.halfmove_clock += 1;
    }

    // Fullmove number
    if state.side_to_move == Color::Black {
        new_state.fullmove_number += 1;
    }

    new_state.side_to_move = state.side_to_move.opponent();
    new_state
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fen::parse_fen_to_board;
    use crate::types::{Color, Piece};

    #[test]
    fn test_make_move_moves_piece() {
        let mut board = parse_fen_to_board("8/8/8/8/8/8/8/1N6");
        make_move(&mut board, &Move { from: 1, to: 18, promotion: None}, None);
        assert_eq!(board[1], None);
        assert_eq!(board[18], Some((Color::White, Piece::Knight)));
    }

    #[test]
    fn test_make_move_captures() {
        let mut board = parse_fen_to_board("8/8/8/p7/8/8/8/R7");
        make_move(&mut board, &Move { from: 0, to: 32, promotion: None}, None);
        assert_eq!(board[0], None);
        assert_eq!(board[32], Some((Color::White, Piece::Rook)));
    }

    #[test]
    fn test_make_move_promotion() {
        let mut board = parse_fen_to_board("8/4P3/8/8/8/8/8/8");
        make_move(&mut board, &Move { from: 52, to: 60, promotion: Some(Piece::Queen) }, None);
        assert_eq!(board[52], None);
        assert_eq!(board[60], Some((Color::White, Piece::Queen)));
    }

    #[test]
    fn test_make_move_en_passant_white() {
        // white pawn on e5 (36), black pawn on d5 (35), EP square d6 (43)
        let mut board = parse_fen_to_board("8/8/8/3pP3/8/8/8/8");
        make_move(&mut board, &Move { from: 36, to: 43, promotion: None }, Some(43));
        assert_eq!(board[36], None); // origin cleared
        assert_eq!(board[43], Some((Color::White, Piece::Pawn))); // pawn moved to EP square
        assert_eq!(board[35], None); // captured pawn removed
    }

    #[test]
    fn test_make_move_en_passant_black() {
        // black pawn on d4 (27), white pawn on e4 (28), EP square e3 (20)
        let mut board = parse_fen_to_board("8/8/8/8/3pP3/8/8/8");
        make_move(&mut board, &Move { from: 27, to: 20, promotion: None }, Some(20));
        assert_eq!(board[27], None);
        assert_eq!(board[20], Some((Color::Black, Piece::Pawn)));
        assert_eq!(board[28], None); // captured pawn removed
    }

    #[test]
    fn test_make_move_kingside_castling() {
        let mut board = parse_fen_to_board("8/8/8/8/8/8/8/4K2R");
        make_move(&mut board, &Move { from: 4, to: 6, promotion: None }, None);
        assert_eq!(board[4], None); // king gone
        assert_eq!(board[6], Some((Color::White, Piece::King))); // king on g1
        assert_eq!(board[5], Some((Color::White, Piece::Rook))); // rook on f1
        assert_eq!(board[7], None); // rook gone from h1
    }

    #[test]
    fn test_make_move_queenside_castling() {
        let mut board = parse_fen_to_board("8/8/8/8/8/8/8/R3K3");
        make_move(&mut board, &Move { from: 4, to: 2, promotion: None }, None);
        assert_eq!(board[4], None);
        assert_eq!(board[2], Some((Color::White, Piece::King))); // king on c1
        assert_eq!(board[3], Some((Color::White, Piece::Rook))); // rook on d1
        assert_eq!(board[0], None); // rook gone from a1
    }
}
