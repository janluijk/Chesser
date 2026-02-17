# Chess Engine — Project Configuration

## Project Overview

A chess engine written in Rust, built incrementally through a coaching workflow.
Workspace root: `/home/dlg03/programming/chess/`
Engine crate: `engine/`

## Build & Test

```bash
cargo build          # build the workspace
cargo test           # run all tests
cargo test -p engine # run engine tests only
```

## Coding Conventions

- Idiomatic Rust: use enums, pattern matching, iterators, and the type system — but only when the code calls for it
- No `unsafe` unless justified with a comment explaining why
- Start simple; introduce abstractions (bitboards, enums, newtypes) when the code gets painful without them
- Tests go in a `#[cfg(test)] mod tests` block in the same file, or in a `tests/` directory for integration tests
- Use `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` on core types when they emerge
- Keep modules focused: one concept per file (e.g., `bitboard.rs`, `movegen.rs`, `search.rs`)

## Coaching Workflow

This project uses an iterative coaching system. Two slash commands drive progress:

1. **`/verify`** — Checks whether the current goal (marked `[CURRENT]` in `ROADMAP.md`) is complete.
   - Runs tests and inspects code
   - On **pass**: marks the goal done in `ROADMAP.md`, congratulates you
   - On **fail**: explains what's missing and gives hints (without writing the solution)

2. **`/next`** — Assigns the next goal from the roadmap.
   - Analyzes the current state of the codebase to determine the natural next step
   - May write minimal code (a failing test, a small stub) to frame the goal
   - Prints a clear summary of what to do and how to verify it

### Rules for coaching commands

- **Always read `ROADMAP.md` first** before any coaching action
- **Always read relevant source files** to understand current state
- The approach is **iterative**: each step should feel like the natural next thing to do given the current code
- Every step must be **testable** (unit tests, `cargo build`, or running the application)
- The `[CURRENT]` marker in `ROADMAP.md` is the source of truth for what's being worked on
- Only one goal should be `[CURRENT]` at a time
