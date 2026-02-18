use std::collections::HashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Color {
    Black,
    White,
}

impl Color {
    pub fn opponent(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
    Pawn,
}

pub type Square = Option<(Color, Piece)>;
pub type Board = [Square; 64];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub promotion: Option<Piece>
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    pub board: Board,
    pub side_to_move: Color,
    pub en_passant: Option<usize>,
    pub castling_rights: [bool; 4],
    pub halfmove_clock: u32,
    pub fullmove_number: u32,
}

impl GameState {
    pub fn new() -> Self {
        use crate::fen::parse_fen;
        parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    }
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub mv: Move,
    pub san: String,
}

#[derive(Debug, Clone)]
pub struct GameMetadata {
    pub event: String,
    pub site: String,
    pub date: String,
    pub round: String,
    pub white: String,
    pub black: String,
    pub result: String,
    pub title: String,
    pub notes: String,
}

impl Default for GameMetadata {
    fn default() -> Self {
        Self {
            event: "?".into(),
            site: "?".into(),
            date: "????.??.??".into(),
            round: "?".into(),
            white: "?".into(),
            black: "?".into(),
            result: "*".into(),
            title: String::new(),
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub initial_state: GameState,
    pub history: Vec<HistoryEntry>,
    pub current_index: usize,
    pub metadata: GameMetadata,
    pub comments: HashMap<usize, String>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            initial_state: GameState::new(),
            history: Vec::new(),
            current_index: 0,
            metadata: GameMetadata::default(),
            comments: HashMap::new(),
        }
    }

    pub fn from_state(state: GameState) -> Self {
        Self {
            initial_state: state,
            history: Vec::new(),
            current_index: 0,
            metadata: GameMetadata::default(),
            comments: HashMap::new(),
        }
    }

    pub fn state_at(&self, n: usize) -> GameState {
        use crate::makemove::apply_move;
        let mut state = self.initial_state.clone();
        for entry in self.history.iter().take(n) {
            state = apply_move(&state, &entry.mv);
        }
        state
    }

    pub fn current_state(&self) -> GameState {
        self.state_at(self.current_index)
    }
}
