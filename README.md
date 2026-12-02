# Car Manufacturers

A practice Rust CLI that stores car and manufacturer records in memory (not in an external database). On startup it seeds a few manufacturers and cars, then prints statistics, lists, searches (price, colour, vintage), and sample updates such as a discount.

This is a learning project for Rust structs, modules, and an in-memory data layer.

## Stack

- Rust (edition 2024)
- Standard library only

## Getting started

Install a recent Rust toolchain with [rustup](https://rustup.rs/), then:

```bash
git clone https://github.com/Kawan-idres/Car-Manufacturers-Rust.git
cd Car-Manufacturers-Rust
cargo run
```

## Project structure

- `src/models` — `Car` and `Manufacturer`
- `src/database` — in-memory store, search, and update helpers
- `src/utils` — terminal output helpers
- `src/main.rs` — seeds data and runs the demo flow
