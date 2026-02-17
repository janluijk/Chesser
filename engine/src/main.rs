#![allow(dead_code)]

mod display;
mod fen;
mod types;
mod movegen;
mod makemove;

use types::{Color, Piece, Board};
use display::print_board;

fn starting_position() -> Board {
    let mut squares = [None; 64];

    let back_rank = [
        (Color::White, Piece::Rook),
        (Color::White, Piece::Knight),
        (Color::White, Piece::Bishop),
        (Color::White, Piece::Queen),
        (Color::White, Piece::King),
        (Color::White, Piece::Bishop),
        (Color::White, Piece::Knight),
        (Color::White, Piece::Rook),
    ];

    let back_rank_black = [
        (Color::Black, Piece::Rook),
        (Color::Black, Piece::Knight),
        (Color::Black, Piece::Bishop),
        (Color::Black, Piece::Queen),
        (Color::Black, Piece::King),
        (Color::Black, Piece::Bishop),
        (Color::Black, Piece::Knight),
        (Color::Black, Piece::Rook),
    ];

    for i in 0..8 {
        squares[i] = Some(back_rank[i]);
        squares[8 + i] = Some((Color::White, Piece::Pawn));
        squares[6 * 8 + i] = Some((Color::Black, Piece::Pawn));
        squares[7 * 8 + i] = Some(back_rank_black[i]);
    }

    squares
}

fn main() {
    let board = starting_position();
    print_board(&board);
}

#[cfg(test)]
mod tests {
    use super::*;

    use fen::parse_fen_to_board;

    #[test]
    fn test_parse_fen_matches_starting_position() {
        let fen_board = parse_fen_to_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
        let manual_board = starting_position();
        assert_eq!(fen_board, manual_board);
    }
}
