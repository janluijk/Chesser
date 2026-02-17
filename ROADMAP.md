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
- [ ] Generate all pseudo-legal moves for a side (`generate_moves(board, color)`) **[CURRENT]**
