use crate::types::{Piece, Color, Move, Board, GameState};
use crate::makemove::make_move;

enum MoveScope {
    All,       // full legal moves (pushes + captures)
    Attacks,   // only squares the pieces attack
}

pub fn legal_moves(state: &GameState) -> Vec<Move> {
    generate_legal_moves(&state.board, state.side_to_move, state.en_passant, state.castling_rights)
}

pub fn generate_legal_moves(board: &Board, color: Color, en_passant: Option<usize>, castling_rights: [bool; 4]) -> Vec<Move> {
    generate_moves(board, color, en_passant, castling_rights).into_iter().filter(|mv| {
        let mut next_board = *board;
        make_move(&mut next_board, mv, en_passant);
        let king_index = find_king(&next_board, color);
        !is_square_attacked(&next_board, king_index, color.opponent())
    }).collect()
}

pub fn generate_moves(board: &Board, color: Color, en_passant: Option<usize>, castling_rights: [bool; 4]) -> Vec<Move> {
    collect_moves(board, color, MoveScope::All, en_passant, castling_rights)
}

pub fn is_square_attacked(board: &Board, index: usize, by_color: Color) -> bool {
    collect_moves(board, by_color, MoveScope::Attacks, None, [false; 4]).iter().any(|mv| mv.to == index)
}

fn generate_knight_moves(board: &Board, index: usize) -> Vec<Move> {
    generate_moves_from_offsets(board, index, &KNIGHT_OFFSETS)
}

fn generate_king_moves(board: &Board, index: usize, castling_rights: [bool; 4]) -> Vec<Move> {
    let mut moves = generate_moves_from_offsets(board, index, &KING_OFFSETS);

    let Some(color) = get_piece_color(board, index) else { return moves };

    let (kingside_right, queenside_right, king_start) = match color {
        Color::White => (castling_rights[0], castling_rights[1], 4usize),
        Color::Black => (castling_rights[2], castling_rights[3], 60usize),
    };

    // Only generate castling if king is on its starting square
    if index != king_start { return moves; }

    // Kingside castling
    if kingside_right
        && board[king_start + 1].is_none()
        && board[king_start + 2].is_none()
        && !is_square_attacked(board, king_start, color.opponent())
        && !is_square_attacked(board, king_start + 1, color.opponent())
        && !is_square_attacked(board, king_start + 2, color.opponent())
    {
        moves.push(Move { from: king_start, to: king_start + 2, promotion: None });
    }

    // Queenside castling
    if queenside_right
        && board[king_start - 1].is_none()
        && board[king_start - 2].is_none()
        && board[king_start - 3].is_none()
        && !is_square_attacked(board, king_start, color.opponent())
        && !is_square_attacked(board, king_start - 1, color.opponent())
        && !is_square_attacked(board, king_start - 2, color.opponent())
    {
        moves.push(Move { from: king_start, to: king_start - 2, promotion: None });
    }

    moves
}

fn generate_rook_moves(board: &Board, index: usize) -> Vec<Move> {
    generate_moves_from_rays(board, index, &ROOK_DIRECTIONS)
}

fn generate_bishop_moves(board: &Board, index: usize) -> Vec<Move> {
    generate_moves_from_rays(board, index, &BISHOP_DIRECTIONS)
}

fn generate_queen_moves(board: &Board, index: usize) -> Vec<Move> {
    generate_moves_from_rays(board, index, &QUEEN_DIRECTIONS)
}

fn generate_pawn_moves(board: &Board, index: usize, en_passant: Option<usize>) -> Vec<Move> {
    let Some(friendly_color) = get_piece_color(board, index) else {
        return Vec::new();
    };

    let mut moves = Vec::new();
    moves.extend(pawn_pushes(board, index, friendly_color));
    moves.extend(pawn_captures(board, index, friendly_color));
    if let Some(ep_square) = en_passant {
        moves.extend(pawn_ep_capture(board, index, friendly_color, ep_square));
    }
    moves
}

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (-1, -2), (1, -2), (-1, 2), (1, 2),
    (-2, -1), (2, -1), (-2, 1), (2, 1),
];

const KING_OFFSETS: [(i8, i8); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1),           (0, 1),
    (1, -1),  (1, 0),  (1, 1),
];

const ROOK_DIRECTIONS: [(i8, i8); 4] = [
    (-1, 0), (1, 0), (0, 1),  (0, -1)
];

const BISHOP_DIRECTIONS: [(i8, i8); 4] = [
    (-1, -1), (1, 1), (-1, 1),  (1, -1)
];

const QUEEN_DIRECTIONS: [(i8, i8); 8] = [
    (-1, 0), (1, 0), (0, 1),  (0, -1),
    (-1, -1), (1, 1), (-1, 1),  (1, -1)
];

fn collect_moves(board: &Board, color: Color, scope: MoveScope, en_passant: Option<usize>, castling_rights: [bool; 4]) -> Vec<Move> {
    let mut moves = Vec::new();

    for index in 0..64 {
        let Some((square_color, piece)) = board[index] else { continue };
        if color != square_color { continue }

        match piece {
            Piece::Pawn => match scope {
                MoveScope::All     => moves.extend(generate_pawn_moves(board, index, en_passant)),
                MoveScope::Attacks => moves.extend(pawn_attack_moves(board, index, color)),
            },
            Piece::Knight => moves.extend(generate_knight_moves(board, index)),
            Piece::Bishop => moves.extend(generate_bishop_moves(board, index)),
            Piece::Rook   => moves.extend(generate_rook_moves(board, index)),
            Piece::Queen  => moves.extend(generate_queen_moves(board, index)),
            Piece::King   => moves.extend(generate_king_moves(board, index, castling_rights)),
        }
    }

    moves
}

fn generate_moves_from_offsets(board: &Board, index: usize, offsets: &[(i8, i8)]) -> Vec<Move> {
    let Some(friendly_color) = get_piece_color(board, index) else {
        return Vec::new();
    };

    offsets
        .iter()
        .filter_map(|&offset| target_square(index, offset))
        .filter(|&target| !is_friendly(board, target, friendly_color))
        .map(|target| Move { from: index, to: target, promotion: None})
        .collect()
}

fn generate_moves_from_rays(board: &Board, index: usize, directions: &[(i8, i8)]) -> Vec<Move> {
    let Some(friendly_color) = get_piece_color(board, index) else {
        return Vec::new();
    };

    directions
        .iter()
        .flat_map(|&direction| walk_ray(board, index, direction, friendly_color))
        .collect()
}

fn target_square(index: usize, (dr, df): (i8, i8)) -> Option<usize> {
    let rank = (index / 8) as i8 + dr;
    let file = (index % 8) as i8 + df;

    if (0..8).contains(&rank) && (0..8).contains(&file) {
        Some((rank * 8 + file) as usize)
    } else {
        None
    }
}

fn get_piece_color(board: &Board, index: usize) -> Option<Color> {
    board[index].map(|(color, _)| color)
}

fn walk_ray(board: &Board, from: usize, direction: (i8, i8), friendly_color: Color) -> Vec<Move> {
    let mut moves = Vec::new();
    let mut current = from;

    loop {
        let Some(target) = target_square(current, direction) else {
            break; // off the board
        };

        if is_friendly(board, target, friendly_color) {
            break; // blocked by own piece
        }

        moves.push(Move { from, to: target, promotion: None});

        if board[target].is_some() {
            break; // captured enemy piece, can't go further
        }

        current = target;
    }

    moves
}

fn pawn_direction(color: Color) -> i8 {
    if color == Color::White { 1 } else { -1 }
}

fn pawn_start_rank(color: Color) -> i8 {
    if color == Color::White { 1 } else { 6 }
}

fn pawn_attack_moves(_board: &Board, from: usize, color: Color) -> Vec<Move> {
    let direction = pawn_direction(color);
    [-1, 1]
        .iter()
        .filter_map(|&df| target_square(from, (direction, df)))
        .map(|to| Move { from, to, promotion: None})
        .collect()
}

fn pawn_pushes(board: &Board, from: usize, color: Color) -> Vec<Move> {
    let mut moves = Vec::new();
    let direction = pawn_direction(color);

    let Some(single) = target_square(from, (direction, 0)) else {
        return moves;
    };

    if board[single].is_some() {
        return moves;
    }


    let rank = (from / 8) as i8;
    if rank == pawn_start_rank(color) {
        if let Some(double) = target_square(from, (direction * 2, 0)) {
            if board[double].is_none() {
                moves.push(Move { from, to: double, promotion: None });
            }
        }
    }

    if is_promotion_rank(single, color) {
        moves.push(Move { from, to: single, promotion: Some(Piece::Rook)});
        moves.push(Move { from, to: single, promotion: Some(Piece::Knight)});
        moves.push(Move { from, to: single, promotion: Some(Piece::Bishop)});
        moves.push(Move { from, to: single, promotion: Some(Piece::Queen)});
    } else {
        moves.push(Move { from, to: single, promotion: None});
    }

    moves
}

fn pawn_captures(board: &Board, from: usize, color: Color) -> Vec<Move> {
    let direction = pawn_direction(color);

    [-1, 1]
        .iter()
        .filter_map(|&df| target_square(from, (direction, df)))
        .filter(|&target| is_enemy(board, target, color))
        .flat_map(|target| {
            if is_promotion_rank(target, color) {
                vec![
                    Move { from, to: target, promotion: Some(Piece::Rook)},
                    Move { from, to: target, promotion: Some(Piece::Knight)},
                    Move { from, to: target, promotion: Some(Piece::Bishop)},
                    Move { from, to: target, promotion: Some(Piece::Queen)}
                ]
            } else {
                vec![ Move { from, to: target, promotion: None}]
            }
        })
        .collect()
}

fn pawn_ep_capture(_board: &Board, from: usize, color: Color, ep_square: usize) -> Vec<Move> {
    let direction = pawn_direction(color);
    [-1i8, 1]
        .iter()
        .filter_map(|&df| target_square(from, (direction, df)))
        .filter(|&target| target == ep_square)
        .map(|target| Move { from, to: target, promotion: None })
        .collect()
}

fn find_king(board: &Board, color: Color) -> usize {
    (0..64)
        .find(|&i| board[i] == Some((color, Piece::King)))
        .expect("king must be on the board")
}

fn is_friendly(board: &Board, index: usize, color: Color) -> bool {
    match board[index] {
        Some((c, _)) => c == color,
        None => false,
    }
}

fn is_enemy(board: &Board, index: usize, color: Color) -> bool {
    match board[index] {
        Some((c, _)) => c != color,
        None => false,
    }
}

fn is_promotion_rank(to: usize, color: Color) -> bool {
    let rank = to / 8;
    (color == Color::White && rank == 7) || (color == Color::Black && rank == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fen::parse_fen_to_board;

    fn move_targets(moves: &[Move]) -> Vec<usize> {
        let mut targets: Vec<usize> = moves.iter().map(|m| m.to).collect();
        targets.sort();
        targets
    }

    #[test]
    fn test_knight_center_has_8_moves() {
        let board = parse_fen_to_board("8/8/8/8/4N3/8/8/8");
        let moves = generate_knight_moves(&board, 28);
        assert_eq!(moves.len(), 8);
    }

    #[test]
    fn test_knight_corner_has_2_moves() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/N7");
        let moves = generate_knight_moves(&board, 0);
        assert_eq!(moves.len(), 2);
        let targets = move_targets(&moves);
        assert_eq!(targets, vec![10, 17]);
    }

    #[test]
    fn test_knight_blocked_by_friendly_piece() {
        let board = parse_fen_to_board("8/8/8/8/8/1P6/8/N7");
        let moves = generate_knight_moves(&board, 0);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].to, 10);
    }

    #[test]
    fn test_knight_can_capture_enemy() {
        let board = parse_fen_to_board("8/8/8/8/8/1p6/8/N7");
        let moves = generate_knight_moves(&board, 0);
        assert_eq!(moves.len(), 2);
    }

    #[test]
    fn test_knight_all_moves_have_correct_from() {
        let board = parse_fen_to_board("8/8/8/8/4N3/8/8/8");
        let moves = generate_knight_moves(&board, 28);
        for m in &moves {
            assert_eq!(m.from, 28);
        }
    }

    #[test]
    fn test_king_center_has_8_moves() {
        let board = parse_fen_to_board("8/8/8/8/4K3/8/8/8");
        let moves = generate_king_moves(&board, 28, [false; 4]);
        assert_eq!(moves.len(), 8);
    }

    #[test]
    fn test_king_corner_has_3_moves() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/K7");
        let moves = generate_king_moves(&board, 0, [false; 4]);
        assert_eq!(moves.len(), 3);
    }

    #[test]
    fn test_king_blocked_by_friendly() {
        // king on a1, friendly pawns on a2 and b2
        let board = parse_fen_to_board("8/8/8/8/8/8/PP6/K7");
        let moves = generate_king_moves(&board, 0, [false; 4]);
        // only b1 is free
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].to, 1);
    }

    #[test]
    fn test_rook_open_board_has_14_moves() {
        // rook on d4 (square 27), empty board — should reach 14 squares
        let board = parse_fen_to_board("8/8/8/8/3R4/8/8/8");
        let moves = generate_rook_moves(&board, 27);
        assert_eq!(moves.len(), 14);
    }

    #[test]
    fn test_king_can_capture_enemy() {
        // white king on a1, black pawn on b2
        let board = parse_fen_to_board("8/8/8/8/8/8/1p6/K7");
        let moves = generate_king_moves(&board, 0, [false; 4]);
        assert_eq!(moves.len(), 3);
    }

    // --- Pawn ---

    #[test]
    fn test_white_pawn_single_push() {
        // white pawn on e2 (square 12), should be able to push to e3 (20)
        let board = parse_fen_to_board("8/8/8/8/8/8/4P3/8");
        let moves = generate_pawn_moves(&board, 12, None);
        assert!(moves.iter().any(|m| m.to == 20));
    }

    #[test]
    fn test_white_pawn_double_push_from_start() {
        // white pawn on e2 (square 12) — can double push to e4 (28)
        let board = parse_fen_to_board("8/8/8/8/8/8/4P3/8");
        let moves = generate_pawn_moves(&board, 12, None);
        assert_eq!(moves.len(), 2);
        let targets = move_targets(&moves);
        assert_eq!(targets, vec![20, 28]);
    }

    #[test]
    fn test_white_pawn_no_double_push_from_rank_3() {
        // white pawn on e3 (square 20) — only single push
        let board = parse_fen_to_board("8/8/8/8/8/4P3/8/8");
        let moves = generate_pawn_moves(&board, 20, None);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].to, 28);
    }

    #[test]
    fn test_white_pawn_blocked_by_piece() {
        // white pawn on e2, friendly piece on e3 — no moves
        let board = parse_fen_to_board("8/8/8/8/8/4N3/4P3/8");
        let moves = generate_pawn_moves(&board, 12, None);
        assert_eq!(moves.len(), 0);
    }

    #[test]
    fn test_white_pawn_double_push_blocked_on_intermediate() {
        // white pawn on e2, piece on e3 blocks double push too
        let board = parse_fen_to_board("8/8/8/8/8/4p3/4P3/8");
        let moves = generate_pawn_moves(&board, 12, None);
        assert_eq!(moves.len(), 0);
    }

    #[test]
    fn test_white_pawn_double_push_blocked_on_target() {
        // white pawn on e2, e3 empty but piece on e4
        let board = parse_fen_to_board("8/8/8/8/4p3/8/4P3/8");
        let moves = generate_pawn_moves(&board, 12, None);
        // single push only
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].to, 20);
    }

    #[test]
    fn test_white_pawn_captures_diagonally() {
        // white pawn on e4 (28), black pieces on d5 (35) and f5 (37)
        let board = parse_fen_to_board("8/8/8/3p1p2/4P3/8/8/8");
        let moves = generate_pawn_moves(&board, 28, None);
        assert_eq!(moves.len(), 3); // push + 2 captures
    }

    #[test]
    fn test_white_pawn_no_capture_on_empty_diagonal() {
        // white pawn on e4, no enemies on diagonals
        let board = parse_fen_to_board("8/8/8/8/4P3/8/8/8");
        let moves = generate_pawn_moves(&board, 28, None);
        assert_eq!(moves.len(), 1); // push only
    }

    #[test]
    fn test_white_pawn_no_capture_on_friendly_diagonal() {
        // white pawn on e4, friendly piece on d5
        let board = parse_fen_to_board("8/8/8/3P4/4P3/8/8/8");
        let moves = generate_pawn_moves(&board, 28, None);
        assert_eq!(moves.len(), 1); // push only
    }

    #[test]
    fn test_black_pawn_single_push() {
        // black pawn on e7 (square 52), pushes to e6 (44)
        let board = parse_fen_to_board("8/4p3/8/8/8/8/8/8");
        let moves = generate_pawn_moves(&board, 52, None);
        assert!(moves.iter().any(|m| m.to == 44));
    }

    #[test]
    fn test_black_pawn_double_push_from_start() {
        // black pawn on e7 (square 52) — can double push to e5 (36)
        let board = parse_fen_to_board("8/4p3/8/8/8/8/8/8");
        let moves = generate_pawn_moves(&board, 52, None);
        assert_eq!(moves.len(), 2);
        let targets = move_targets(&moves);
        assert_eq!(targets, vec![36, 44]);
    }

    #[test]
    fn test_black_pawn_captures_diagonally() {
        // black pawn on e5 (36), white pieces on d4 (27) and f4 (29)
        let board = parse_fen_to_board("8/8/8/4p3/3P1P2/8/8/8");
        let moves = generate_pawn_moves(&board, 36, None);
        assert_eq!(moves.len(), 3); // push + 2 captures
    }

    #[test]
    fn test_pawn_on_a_file_only_captures_right() {
        // white pawn on a4 (24), black piece on b5 (33)
        let board = parse_fen_to_board("8/8/8/1p6/P7/8/8/8");
        let moves = generate_pawn_moves(&board, 24, None);
        assert_eq!(moves.len(), 2); // push + 1 capture
    }

    #[test]
    fn test_pawn_on_h_file_only_captures_left() {
        // white pawn on h4 (31), black piece on g5 (38)
        let board = parse_fen_to_board("8/8/8/6p1/7P/8/8/8");
        let moves = generate_pawn_moves(&board, 31, None);
        assert_eq!(moves.len(), 2); // push + 1 capture
    }

    // --- Rook ---

    #[test]
    fn test_rook_corner_has_14_moves() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/R7");
        let moves = generate_rook_moves(&board, 0);
        assert_eq!(moves.len(), 14);
    }

    #[test]
    fn test_rook_blocked_by_friendly() {
        // rook on a1, friendly pawn on a3 — can reach a2 but not a3+
        let board = parse_fen_to_board("8/8/8/8/8/P7/8/R7");
        let moves = generate_rook_moves(&board, 0);
        // a2 (8) + b1-h1 (7) = 8
        assert_eq!(moves.len(), 8);
    }

    #[test]
    fn test_rook_captures_enemy_then_stops() {
        // rook on a1, black pawn on a3 — can reach a2 and capture a3
        let board = parse_fen_to_board("8/8/8/8/8/p7/8/R7");
        let moves = generate_rook_moves(&board, 0);
        // a2 (8), a3 capture (16) + b1-h1 (7) = 9
        assert_eq!(moves.len(), 9);
    }

    // --- Bishop ---

    #[test]
    fn test_bishop_center_has_13_moves() {
        // bishop on d4 (square 27)
        let board = parse_fen_to_board("8/8/8/8/3B4/8/8/8");
        let moves = generate_bishop_moves(&board, 27);
        assert_eq!(moves.len(), 13);
    }

    #[test]
    fn test_bishop_corner_has_7_moves() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/B7");
        let moves = generate_bishop_moves(&board, 0);
        assert_eq!(moves.len(), 7);
    }

    #[test]
    fn test_bishop_blocked_by_friendly() {
        // bishop on a1, friendly pawn on c3
        let board = parse_fen_to_board("8/8/8/8/8/2P5/8/B7");
        let moves = generate_bishop_moves(&board, 0);
        // only b2 on that diagonal
        assert_eq!(moves.len(), 1);
    }

    #[test]
    fn test_bishop_captures_enemy_then_stops() {
        // bishop on a1, black pawn on c3
        let board = parse_fen_to_board("8/8/8/8/8/2p5/8/B7");
        let moves = generate_bishop_moves(&board, 0);
        // b2 + capture c3
        assert_eq!(moves.len(), 2);
    }

    // --- Queen ---

    #[test]
    fn test_queen_center_has_27_moves() {
        // queen on d4 (square 27)
        let board = parse_fen_to_board("8/8/8/8/3Q4/8/8/8");
        let moves = generate_queen_moves(&board, 27);
        assert_eq!(moves.len(), 27);
    }

    #[test]
    fn test_queen_corner_has_21_moves() {
        let board = parse_fen_to_board("8/8/8/8/8/8/8/Q7");
        let moves = generate_queen_moves(&board, 0);
        assert_eq!(moves.len(), 21);
    }

    // --- All moves ---

    #[test]
    fn test_generate_moves_starting_position() {
        // standard starting position — white has 20 moves (16 pawn + 4 knight)
        let board = parse_fen_to_board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
        let moves = generate_moves(&board, Color::White, None, [false; 4]);
        assert_eq!(moves.len(), 20);
    }

    // --- Square attacks ---

    #[test]
    fn test_square_attacked_by_knight() {
        // white knight on e4 (28) attacks d6 (43)
        let board = parse_fen_to_board("8/8/8/8/4N3/8/8/8");
        assert!(is_square_attacked(&board, 43, Color::White));
        assert!(!is_square_attacked(&board, 44, Color::White));
    }

    #[test]
    fn test_square_attacked_by_rook() {
        // white rook on a1 (0) attacks a8 (56) but not b2 (9)
        let board = parse_fen_to_board("8/8/8/8/8/8/8/R7");
        assert!(is_square_attacked(&board, 56, Color::White));
        assert!(!is_square_attacked(&board, 9, Color::White));
    }

    #[test]
    fn test_square_not_attacked_by_wrong_color() {
        // white knight on e4 — black does NOT attack d6
        let board = parse_fen_to_board("8/8/8/8/4N3/8/8/8");
        assert!(!is_square_attacked(&board, 43, Color::Black));
    }

    #[test]
    fn test_pawn_attacks_diagonal_not_forward() {
        // white pawn on e4 (28) attacks d5 (35) and f5 (37), but NOT e5 (36)
        let board = parse_fen_to_board("8/8/8/8/4P3/8/8/8");
        assert!(is_square_attacked(&board, 35, Color::White));
        assert!(is_square_attacked(&board, 37, Color::White));
        assert!(!is_square_attacked(&board, 36, Color::White));
    }

    // --- Legal moves ---

    #[test]
    fn test_legal_moves_filters_pinned_piece() {
        // white king on e1 (4), white rook on d1 (3), black rook on a1 (0)
        // the white rook on d1 is pinned to the king — it can only move along the a1-e1 ray
        let board = parse_fen_to_board("8/8/8/8/8/8/8/r2RK3");
        let legal = generate_legal_moves(&board, Color::White, None, [false; 4]);
        // rook can move to a1 (capture), b1, c1 (3 moves along pin ray)
        // king can move to d2, e2, f2, f1 (4 moves — not d1 which is own piece)
        assert_eq!(legal.len(), 7);
    }

    #[test]
    fn test_legal_moves_must_escape_check() {
        // white king on e1 (4), black rook on e8 (60) — king is in check
        let board = parse_fen_to_board("4r3/8/8/8/8/8/8/4K3");
        let legal = generate_legal_moves(&board, Color::White, None, [false; 4]);
        // king must move off the e-file: d1, d2, f1, f2 (4 moves)
        assert_eq!(legal.len(), 4);
    }

    // --- Promotion ---

    #[test]
    fn test_white_pawn_promotion_generates_four_moves() {
        // white pawn on e7 (52), empty e8 — should generate 4 promotion moves
        let board = parse_fen_to_board("8/4P3/8/8/8/8/8/8");
        let moves = generate_pawn_moves(&board, 52, None);
        assert_eq!(moves.len(), 4);
        assert!(moves.iter().all(|m| m.to == 60));
        assert!(moves.iter().any(|m| m.promotion == Some(Piece::Queen)));
        assert!(moves.iter().any(|m| m.promotion == Some(Piece::Rook)));
        assert!(moves.iter().any(|m| m.promotion == Some(Piece::Bishop)));
        assert!(moves.iter().any(|m| m.promotion == Some(Piece::Knight)));
    }

    // --- En passant ---

    #[test]
    fn test_en_passant_capture_white() {
        // white pawn on e5 (36), black pawn on d5 (35), en passant target is d6 (43)
        let board = parse_fen_to_board("8/8/8/3pP3/8/8/8/8");
        let moves = generate_pawn_moves(&board, 36, Some(43));
        // single push to e6 (44) + en passant capture on d6 (43)
        assert_eq!(moves.len(), 2);
        assert!(moves.iter().any(|m| m.to == 43));
        assert!(moves.iter().any(|m| m.to == 44));
    }

    #[test]
    fn test_en_passant_capture_black() {
        // black pawn on d4 (27), white pawn on e4 (28), EP square e3 (20)
        let board = parse_fen_to_board("8/8/8/8/3pP3/8/8/8");
        let moves = generate_pawn_moves(&board, 27, Some(20));
        // single push to d3 (19) + en passant capture on e3 (20)
        assert_eq!(moves.len(), 2);
        assert!(moves.iter().any(|m| m.to == 20));
        assert!(moves.iter().any(|m| m.to == 19));
    }

    #[test]
    fn test_en_passant_not_available_without_ep_square() {
        // same position but no EP square — only push
        let board = parse_fen_to_board("8/8/8/3pP3/8/8/8/8");
        let moves = generate_pawn_moves(&board, 36, None);
        assert_eq!(moves.len(), 1);
        assert!(moves.iter().any(|m| m.to == 44));
    }

    // --- Castling ---

    #[test]
    fn test_white_kingside_castling() {
        // white king on e1, rook on h1, empty f1/g1
        let board = parse_fen_to_board("8/8/8/8/8/8/8/4K2R");
        let rights = [true, false, false, false]; // white kingside only
        let moves = generate_king_moves(&board, 4, rights);
        // normal king moves + kingside castle (g1 = 6)
        assert!(moves.iter().any(|m| m.to == 6));
    }

    #[test]
    fn test_white_queenside_castling() {
        // white king on e1, rook on a1, empty b1/c1/d1
        let board = parse_fen_to_board("8/8/8/8/8/8/8/R3K3");
        let rights = [false, true, false, false]; // white queenside only
        let moves = generate_king_moves(&board, 4, rights);
        // normal king moves + queenside castle (c1 = 2)
        assert!(moves.iter().any(|m| m.to == 2));
    }

    #[test]
    fn test_castling_blocked_by_piece() {
        // white king on e1, rook on h1, knight on f1
        let board = parse_fen_to_board("8/8/8/8/8/8/8/4KN1R");
        let rights = [true, false, false, false];
        let moves = generate_king_moves(&board, 4, rights);
        // no castling — f1 is occupied
        assert!(!moves.iter().any(|m| m.to == 6));
    }

    #[test]
    fn test_castling_blocked_by_check() {
        // white king on e1, rook on h1, black rook on e8 (king in check)
        let board = parse_fen_to_board("4r3/8/8/8/8/8/8/4K2R");
        let rights = [true, false, false, false];
        let moves = generate_king_moves(&board, 4, rights);
        // no castling — king is in check
        assert!(!moves.iter().any(|m| m.to == 6));
    }

    #[test]
    fn test_castling_blocked_by_passing_through_check() {
        // white king on e1, rook on h1, black rook on f8 (f1 attacked)
        let board = parse_fen_to_board("5r2/8/8/8/8/8/8/4K2R");
        let rights = [true, false, false, false];
        let moves = generate_king_moves(&board, 4, rights);
        assert!(!moves.iter().any(|m| m.to == 6));
    }

    #[test]
    fn test_black_kingside_castling() {
        let board = parse_fen_to_board("4k2r/8/8/8/8/8/8/8");
        let rights = [false, false, true, false];
        let moves = generate_king_moves(&board, 60, rights);
        assert!(moves.iter().any(|m| m.to == 62));
    }
}
