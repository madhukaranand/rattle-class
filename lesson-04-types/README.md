# Lesson 4: Types with invariants and models

Video: https://www.youtube.com/watch?v=6h4ze8WB_44

- `even.rt`: `Even`, with a `ghost` invariant and a `Model`. This example leaves two goals, which the default tactic proves.
- `score.rt`: a trait with a ghost member, and its impl for `Card`
- `pause.rt`: types are linear by default; `#[derive(Drop)]` gives Rust's usual behavior

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Write a type `Small` that holds a `u8` below 100, with a ghost invariant and a `new` function.

## Source

`rattle/docs/GUIDE.md` (Invariants and models; Types are linear unless they implement Drop) and `rattle/docs/REFERENCE.md`.
