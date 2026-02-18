use crate::types::{Color, Piece, Square, Board, GameState};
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

pub fn square_name_to_index(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.len() != 2 { return None; }
    let file = bytes[0].wrapping_sub(b'a');
    let rank = bytes[1].wrapping_sub(b'1');
    if file < 8 && rank < 8 {
        Some((rank as usize) * 8 + file as usize)
    } else {
        None
    }
}

pub fn index_to_square_name(index: usize) -> String {
    let file = (b'a' + (index % 8) as u8) as char;
    let rank = (b'1' + (index / 8) as u8) as char;
    format!("{}{}", file, rank)
}

pub fn parse_fen(fen: &str) -> GameState {
    let parts: Vec<&str> = fen.split_whitespace().collect();
    let board = parse_fen_to_board(parts[0]);

    let side_to_move = if parts.get(1) == Some(&"b") { Color::Black } else { Color::White };

    let castling_str = parts.get(2).copied().unwrap_or("-");
    let castling_rights = [
        castling_str.contains('K'),
        castling_str.contains('Q'),
        castling_str.contains('k'),
        castling_str.contains('q'),
    ];

    let en_passant = parts.get(3)
        .and_then(|&s| if s == "-" { None } else { square_name_to_index(s) });

    let halfmove_clock = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
    let fullmove_number = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);

    GameState { board, side_to_move, en_passant, castling_rights, halfmove_clock, fullmove_number }
}

pub fn gamestate_to_fen(state: &GameState) -> String {
    let mut fen = board_to_fen(&state.board);

    fen.push(' ');
    fen.push(if state.side_to_move == Color::White { 'w' } else { 'b' });

    fen.push(' ');
    let mut castling = String::new();
    if state.castling_rights[0] { castling.push('K'); }
    if state.castling_rights[1] { castling.push('Q'); }
    if state.castling_rights[2] { castling.push('k'); }
    if state.castling_rights[3] { castling.push('q'); }
    if castling.is_empty() { castling.push('-'); }
    fen.push_str(&castling);

    fen.push(' ');
    match state.en_passant {
        Some(sq) => fen.push_str(&index_to_square_name(sq)),
        None => fen.push('-'),
    }

    fen.push_str(&format!(" {} {}", state.halfmove_clock, state.fullmove_number));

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
    fn test_parse_full_fen() {
        let state = parse_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
        assert_eq!(state.side_to_move, Color::Black);
        assert_eq!(state.castling_rights, [true, true, true, true]);
        assert_eq!(state.en_passant, Some(20)); // e3
        assert_eq!(state.halfmove_clock, 0);
        assert_eq!(state.fullmove_number, 1);
    }

    #[test]
    fn test_full_fen_roundtrip() {
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/8/8/8/8/8/8/4K2R w K - 0 1",
        ];
        for fen in fens {
            let state = parse_fen(fen);
            assert_eq!(gamestate_to_fen(&state), fen, "roundtrip failed for: {}", fen);
        }
    }

    #[test]
    fn test_gamestate_new() {
        let state = GameState::new();
        assert_eq!(gamestate_to_fen(&state), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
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
