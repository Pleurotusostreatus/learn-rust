# learn-rust
Tracking for short works completed while learning Rust.

## Project Euler Solutions

| Problem | Crate | Topic |
| --- | --- | --- |
| #1 | `sum_3_5_multiples` | Multiples of 3 or 5 below 1,000 |
| #2 | `fibonacci_calc` | Even Fibonacci numbers below 4,000,000 |
| #3 | `largest_prime_factor` | Largest prime factor of `600_851_475_143` |
| #4 | `largest_palindrome_product` | Largest palindrome product of two 3-digit numbers |

## *The Rust Programming Language* Exercises

- `hello_world` & `hello_cargo` — Getting started with `rustc` and Cargo
- `guessing_game` — CLI number-guessing game
- `variables`, `functions`, `branches`, `loops` — Core language fundamentals
- `temperature_converter` — Fahrenheit/Celsius converter
- `first_word` — Ownership & string slices

## Running a Solution

```bash
cargo run --manifest-path largest_prime_factor/Cargo.toml
cargo test --manifest-path largest_prime_factor/Cargo.toml
```
