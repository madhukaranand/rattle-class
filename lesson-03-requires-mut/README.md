# Lesson 3: requires, &mut and reading open goals

Video: https://www.youtube.com/watch?v=9iYx1yGS22M

- `snippets.rt`: a closure with `requires`, the contract of `Vec::push`, and `Stack::pop`
- `prove.rt`: stating a fact once with `prove!`
- `holes.antt`: a proof with a `?` hole. Run `bazel run //PACKAGE:NAME.dev` and the build prints the open goal and the facts you can use.

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Write `bump(n: &mut u8)`, which adds one, with a `requires` and an `ensures` that use `n.old` and `n.new`.

## Source

`rattle/docs/REFERENCE.md`, sections Contracts, Each clause, Empty slots and snapshots, and Proofs.
