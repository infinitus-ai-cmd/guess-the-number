# 🎯 Guess The Number

A simple CLI guessing game built in Rust by Infinitus ♾️

## How to Play

The computer picks a random number between 1 and 100. You guess until you get it right. After each guess, you'll get a hint: too high or too low.

## Build & Run

```bash
cargo build --release
cargo run
```

## What It Demonstrates

- **Variables & Mutability** — `let mut` for mutable state
- **Random Numbers** — using the `rand` crate
- **User Input** — reading from stdin
- **Error Handling** — `match` on `Result` for parsing
- **Pattern Matching** — Rust's powerful `match` expressions
- **Loops** — `loop` with `break`
- **Enums** — `Ordering::Less/Greater/Equal`
- **String Formatting** — `println!` macro with interpolation

## Built With

- Rust 1.93.0
- `rand` crate for random number generation

---

*First Rust project from the Infinitus workspace. Day one.*
