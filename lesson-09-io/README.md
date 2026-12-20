# Lesson 9: Printing, IO and unconfined code

Video: https://www.youtube.com/watch?v=ufKyQkhadq4

A function with no contract does no IO of its own, and a `#[total]` function does no IO at all, since a system call may block. `#[unconfined]` lets a function exit and do any IO, such as `println!`. A `main` that prints has to be unconfined, so it can't be total or have an `ensures`. Crates in the Rust dialect default to unconfined.

- `hello.rt`: written for this class. An unconfined `main` that prints.
- `cat_excerpt.rt`: `write_all` and `main` from Anthropic's `cat` program, with IO contracts. `requires io` is about the system calls made so far, `always io` holds after each system call the function makes, and `ensures io` holds when it returns.

These files have not been built or checked with Bazel here. `cat_excerpt.rt` leaves out `copy`; read the full program in Anthropic's repo.

## Homework

Write an unconfined `main` that prints a greeting. Then read `rattle/tests/programs/cat/src/main.rt` and find `copy`'s contract.

## Source

`rattle/docs/GUIDE.md` (Contracts), `rattle/docs/REFERENCE.md` (Each clause), and `rattle/tests/programs/cat`.
