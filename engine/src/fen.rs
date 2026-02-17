use crate::types::{Color, Piece, Square, Board};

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
}
