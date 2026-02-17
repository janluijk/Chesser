use crate::types::{Color, Piece, Square, Board};

pub fn convert_piece_to_char(color: Color, piece: Piece) -> char {
    let mut piece_as_char = match piece {
        Piece::Rook => 'r',
        Piece::Knight => 'n',
        Piece::Bishop => 'b',
        Piece::Queen => 'q',
        Piece::King => 'k',
        Piece::Pawn => 'p',
    };

    if color == Color::White {
        piece_as_char = piece_as_char.to_ascii_uppercase()
    };

    piece_as_char
}

pub fn convert_square_to_char(square: Square) -> char {
    match square {
        None => '.',
        Some((color, piece)) => convert_piece_to_char(color, piece),
    }
}

pub fn print_board(squares: &Board) {
    for rank in (0..8).rev() {
        print!(" {} |", rank + 1);
        for file in 0..8 {
            let index = rank * 8 + file;
            print!(" {}", convert_square_to_char(squares[index]));
        }
        println!();
    }
    println!("   +----------------");
    println!("     a b c d e f g h");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_white_pieces() {
        assert_eq!(convert_piece_to_char(Color::White, Piece::Rook), 'R');
        assert_eq!(convert_piece_to_char(Color::White, Piece::Knight), 'N');
        assert_eq!(convert_piece_to_char(Color::White, Piece::Bishop), 'B');
        assert_eq!(convert_piece_to_char(Color::White, Piece::Queen), 'Q');
        assert_eq!(convert_piece_to_char(Color::White, Piece::King), 'K');
        assert_eq!(convert_piece_to_char(Color::White, Piece::Pawn), 'P');
    }

    #[test]
    fn test_black_pieces() {
        assert_eq!(convert_piece_to_char(Color::Black, Piece::Rook), 'r');
        assert_eq!(convert_piece_to_char(Color::Black, Piece::Knight), 'n');
        assert_eq!(convert_piece_to_char(Color::Black, Piece::Bishop), 'b');
        assert_eq!(convert_piece_to_char(Color::Black, Piece::Queen), 'q');
        assert_eq!(convert_piece_to_char(Color::Black, Piece::King), 'k');
        assert_eq!(convert_piece_to_char(Color::Black, Piece::Pawn), 'p');
    }
}

