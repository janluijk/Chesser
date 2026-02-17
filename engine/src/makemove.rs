use crate::types::{Square, Board, Move};

pub fn make_move(board: &mut Board, mv: &Move) {
    let square: Square = board[mv.from];
    let Some((color, _)) = square else { return };

    board[mv.to] = square;
    board[mv.from] = None;

    let Some(promoted_piece) = mv.promotion else { return };

    board[mv.to] = Some((color, promoted_piece));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fen::parse_fen_to_board;
    use crate::types::{Color, Piece};

    #[test]
    fn test_make_move_moves_piece() {
        // white knight on b1 (1), move to c3 (18)
        let mut board = parse_fen_to_board("8/8/8/8/8/8/8/1N6");
        make_move(&mut board, &Move { from: 1, to: 18, promotion: None});
        assert_eq!(board[1], None);
        assert_eq!(board[18], Some((Color::White, Piece::Knight)));
    }

    #[test]
    fn test_make_move_captures() {
        // white rook on a1 (0), black pawn on a5 (32)
        let mut board = parse_fen_to_board("8/8/8/p7/8/8/8/R7");
        make_move(&mut board, &Move { from: 0, to: 32, promotion: None});
        assert_eq!(board[0], None);
        assert_eq!(board[32], Some((Color::White, Piece::Rook)));
    }

    #[test]
    fn test_make_move_promotion() {
        // white pawn on e7 (52), promote to queen on e8 (60)
        let mut board = parse_fen_to_board("8/4P3/8/8/8/8/8/8");
        make_move(&mut board, &Move { from: 52, to: 60, promotion: Some(Piece::Queen) });
        assert_eq!(board[52], None);
        assert_eq!(board[60], Some((Color::White, Piece::Queen)));
    }
}
