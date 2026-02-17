use crate::types::{Color, Piece, Square, Board};
use crate::display::convert_piece_to_char;

pub fn convert_char_to_square(mut letter: char) -> Square {
    if !letter.is_ascii() {
        return None
    }

    let mut color = Color::Black;

    if letter.is_uppercase() {
        color = Color::White;

        letter = letter.to_ascii_lowercase();
    }

    let piece = match letter {
        'p' => Piece::Pawn,
        'r' => Piece::Rook,
        'n' => Piece::Knight,
        'b' => Piece::Bishop,
        'q' => Piece::Queen,
        'k' => Piece::King,
        _ => return None
    };

    Some((color, piece))
}

pub fn parse_fen_to_board(fen: &str) -> Board {
    let mut board: Board = [None; 64];

    for (rank, rank_string) in fen.split('/').enumerate() {
        let mut index = (7 - rank) * 8;

        for character in rank_string.chars() {
            if character.is_ascii_digit() {
                index += character.to_digit(10).unwrap() as usize;
            } else {
                board[index] = convert_char_to_square(character);
                index += 1;
            }
        }
    }

    board
}

pub fn board_to_fen(board: &Board) -> String {
    let mut fen = String::new();

    for rank in (0..8).rev() {
        let mut empty = 0;

        for file in 0..8 {
            let index = rank * 8 + file;
            match board[index] {
                None => empty += 1,
                Some((color, piece)) => {
                    if empty > 0 {
                        fen.push(char::from_digit(empty, 10).unwrap());
                        empty = 0;
                    }
                    fen.push(convert_piece_to_char(color, piece));
                }
            }
        }

        if empty > 0 {
            fen.push(char::from_digit(empty, 10).unwrap());
        }

        if rank > 0 {
            fen.push('/');
        }
    }

    fen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_to_square_white() {
        assert_eq!(convert_char_to_square('R'), Some((Color::White, Piece::Rook)));
        assert_eq!(convert_char_to_square('N'), Some((Color::White, Piece::Knight)));
        assert_eq!(convert_char_to_square('B'), Some((Color::White, Piece::Bishop)));
        assert_eq!(convert_char_to_square('Q'), Some((Color::White, Piece::Queen)));
        assert_eq!(convert_char_to_square('K'), Some((Color::White, Piece::King)));
        assert_eq!(convert_char_to_square('P'), Some((Color::White, Piece::Pawn)));
    }

    #[test]
    fn test_char_to_square_black() {
        assert_eq!(convert_char_to_square('r'), Some((Color::Black, Piece::Rook)));
        assert_eq!(convert_char_to_square('n'), Some((Color::Black, Piece::Knight)));
        assert_eq!(convert_char_to_square('b'), Some((Color::Black, Piece::Bishop)));
        assert_eq!(convert_char_to_square('q'), Some((Color::Black, Piece::Queen)));
        assert_eq!(convert_char_to_square('k'), Some((Color::Black, Piece::King)));
        assert_eq!(convert_char_to_square('p'), Some((Color::Black, Piece::Pawn)));
    }

    #[test]
    fn test_char_to_square_invalid() {
        assert_eq!(convert_char_to_square('.'), None);
        assert_eq!(convert_char_to_square('x'), None);
        assert_eq!(convert_char_to_square(' '), None);
    }

    #[test]
    fn test_parse_fen_starting_position() {
        let board = parse_fen_to_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
        assert_eq!(board[0], Some((Color::White, Piece::Rook)));
        assert_eq!(board[4], Some((Color::White, Piece::King)));
        assert_eq!(board[8], Some((Color::White, Piece::Pawn)));
        assert_eq!(board[28], None);
        assert_eq!(board[48], Some((Color::Black, Piece::Pawn)));
        assert_eq!(board[60], Some((Color::Black, Piece::King)));
        assert_eq!(board[63], Some((Color::Black, Piece::Rook)));
    }

    #[test]
    fn test_parse_fen_empty_board() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/8");
        for i in 0..64 {
            assert_eq!(board[i], None);
        }
    }

    #[test]
    fn test_board_to_fen_starting_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
        let board = parse_fen_to_board(fen);
        assert_eq!(board_to_fen(&board), fen);
    }

    #[test]
    fn test_board_to_fen_empty_board() {
        let board: Board = [None; 64];
        assert_eq!(board_to_fen(&board), "8/8/8/8/8/8/8/8");
    }

    #[test]
    fn test_board_to_fen_roundtrip() {
        let positions = [
            "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR",
            "r1bqkbnr/pppppppp/2n5/8/4P3/8/PPPP1PPP/RNBQKBNR",
            "8/8/8/4k3/8/8/8/4K3",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R",
        ];
        for fen in positions {
            let board = parse_fen_to_board(fen);
            assert_eq!(board_to_fen(&board), fen, "roundtrip failed for: {}", fen);
        }
    }
}
