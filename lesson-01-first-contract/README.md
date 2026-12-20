# Lesson 1: Your first contract

Video: https://www.youtube.com/watch?v=9KBjixLEvgY

A function with a contract (`#[total]` and `ensures`), the spec it refers to, and its proof.

- `src/lib.rt`: `max`, with `ensures { result ≡ specs.larger x y }`
- `specs/Lib.antt`: `larger`, written in AnTT
- `proofs/Lib.antt`: the proof of `max`, one `grind_qf` per branch

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Write `min`, with `ensures { result ≡ specs.smaller x y }`, define `smaller` in `specs/Lib.antt`, and prove it the same way.

## Source

`rattle/docs/GUIDE.md`, sections Contracts and Proofs.
