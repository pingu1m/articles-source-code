# How Rust Handles Recursion and Its Limitations — Code Examples

Companion code for the article **"How Rust Handles Recursion and Its Limitations"**.

## What's Inside

| Module | What It Demonstrates |
|---|---|
| `src/factorial.rs` | Classic recursion vs. tail-recursive variant; shows Rust does **not** guarantee TCO |
| `src/stack_overflow.rs` | Triggering and detecting stack overflow with `std::thread::Builder::stack_size` |
| `src/tree_depth.rs` | Converting recursive binary-tree depth to an iterative explicit-stack version |
| `src/trampoline.rs` | The trampoline pattern (`Bounce<T>` enum) for safe, stack-free recursion |
| `src/main.rs` | Fibonacci benchmark comparing recursive, iterative, and trampoline approaches |

## Running

```bash
# Compile and run tests
cargo test

# Run the benchmark binary
cargo run --release
```

## Requirements

- Rust 1.70+ (edition 2021)
- No external crate dependencies
