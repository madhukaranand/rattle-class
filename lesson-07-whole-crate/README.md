# Lesson 7: A whole crate, from Bazel file to passing build

Video: https://www.youtube.com/watch?v=c8cxEcXd3qs

The `sift` crate exactly as Anthropic's `rattle` skill gives it, with `small` and `find`.

```
sift/
├── BUILD.bazel
├── src/lib.rt
├── specs/Lib.antt
└── proofs/
    ├── Invariants.antt
    └── Lib.antt
```

The work loop:

1. `bazel run //PACKAGE:sift.dev` after each edit. It prints each open goal and its facts.
2. Give every loop its invariant first.
3. For each open goal, ask whether it is true from the printed facts. If not, strengthen an invariant or an `ensures`. If so, add a lemma or answer that goal.
4. You are done when `bazel build` exits with 0.

Never get a pass by weakening a contract or switching proofs off.

This crate has not been built here. To build it, place it in a Bazel module that depends on Rattle; see `rattle/tests/outside` in Anthropic's repo.

## Homework

In the video, the homework is to add `find` yourself. It is already here, so try writing its proofs again from an empty `proofs/Lib.antt`.

## Source

The `rattle` Agent Skill in anthropics/rattle (`skills/rattle/SKILL.md`), section A whole crate.
