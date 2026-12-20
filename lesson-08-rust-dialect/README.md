# Lesson 8: Starting from Rust with the Rust dialect

Video: https://www.youtube.com/watch?v=vQFTYtEPIk8

With `#![dialect(Rust)]`, or in a `.rs` file, ordinary Rust is proved safe with no contracts. Overflow, division by zero and bad indices panic as in Rust, and a panic aborts. Safe is all it proves: the program may still panic, run forever or print the wrong answer.

- `word_frequency_excerpt.rs`: part of the `word_frequency` program from Anthropic's tests, proved safe with no contract and no `proofs/`
- `parse.rt`: written for this class. One function moved into a `.rt` file so it can carry a contract.

Rules for `.rs` files: no contracts, no ghost code, and `#[total]` counts as a contract. A `.rs` crate root makes the crate unconfined. In the dialect, comparisons, maps, sets and sorting are loose and proved only safe.

These files have not been built or checked with Bazel here.

## Homework

Build a small Rust program of your own as a `.rs` crate, then move one function to a `.rt` file and give it a contract.

## Source

`rattle/tests/dialect/README.md`, `rattle/tests/first_programs/word_frequency`, and `rattle/docs/REFERENCE.md` (Starting with no proofs).
