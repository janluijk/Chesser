# Chess Engine Roadmap

Progress is tracked per milestone. Sub-goals are determined dynamically by `/next` based on the current state of the codebase.

- [ ] 1. Board representation (squares, pieces, bitboards, board struct)
- [ ] 2. FEN parsing and serialization
- [ ] 3. Move representation and move generation
- [ ] 4. Make/unmake move
- [ ] 5. Perft testing (correctness validation)
- [ ] 6. Evaluation (material, piece-square tables, positional terms)
- [ ] 7. Search (negamax, alpha-beta, iterative deepening)
- [ ] 8. UCI protocol
- [ ] 9. Optimizations (move ordering, transposition table, quiescence, pruning)

## Active Goals

<!-- /next appends concrete goals here; /verify checks them off -->
- [x] Define `Color` and `PieceKind` enums with a `to_char` helper, and a test that round-trips each piece
- [x] Switch board from `[char; 64]` to `[Option<(Color, PieceKind)>; 64]` — wire `print_board` through `convert_piece_to_char`
- [x] Add `convert_char_to_square` — parse a char like `'R'` or `'p'` back into a `Square`
- [x] Parse a FEN piece-placement string into a `Board`
- [ ] ~~Add error handling to `parse_fen_to_board`~~ (skipped for now)
- [x] Define a `Move` type and generate pseudo-legal moves for knights
- [x] Generate pseudo-legal king moves (non-castling)
- [x] Generate pseudo-legal sliding moves (rook, bishop, queen)
- [x] Generate pseudo-legal pawn moves (single push, double push, captures)
- [x] Generate all pseudo-legal moves for a side (`generate_moves(board, color)`)
- [x] Implement `make_move` — apply a move to a board (move piece, clear origin, handle capture)
- [x] Implement `is_square_attacked(board, square, by_color)` — check if any piece of a given color attacks a square
- [x] Implement `generate_legal_moves` — filter pseudo-legal moves to exclude those that leave the king in check
- [ ] ~~Implement perft~~ (deferred — focusing on complete board functionality first)
- [x] Implement pawn promotion
- [x] Introduce a `GameState` struct to hold board + side to move + en passant square + castling rights
- [x] Implement en passant (move generation + make_move)
- [x] Implement castling (move generation + make_move)
- [x] Switch to GameState-based API (full FEN, apply_move, GameState::new)
- [x] Implement text protocol over stdin/stdout (position, fen, legalmoves, move, status, quit)
- [x] Connect GUI to engine via Quickshell Process (click-to-move, status display)
