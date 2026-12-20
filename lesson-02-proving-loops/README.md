# Lesson 2: Proving loops with invariants and measures

Video: https://www.youtube.com/watch?v=Fxbv2weFdcI

A `for` loop proved correct with an invariant. The crate is named `spikes`.

- `specs/Lib.antt`: `above`, a recursive spec (its imports are not shown in the reference)
- `src/lib.rt`: `count_above`
- `proofs/Invariants.antt`: the loop invariant. The default tactic proves each goal.

A `while` loop also needs a measure, such as `loop-index-measure = λ now. length now.bytes - now.index`.

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Write `count_below`, which counts readings below the limit. Update the spec, the code and the invariant.

## Source

`rattle/docs/REFERENCE.md`, section A loop.
