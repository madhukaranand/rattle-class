# Lesson 5: Lemmas by induction

Video: https://www.youtube.com/watch?v=7tM4GddeSPg

Rattle's tactics don't do induction. When a goal needs a fact about every list, state it as a lemma and prove it by cases, with a recursive call.

- `specs/Lib.antt`: `below`, which keeps the items under a limit
- `proofs/Lib.antt`: the `below-append` lemma, added to `default_tactic`. The lemma must be `pub` and come above the `ruleset` line.

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Prove `sum (xs ++ ys) ≡ sum xs + sum ys` by induction on `xs`.

## Source

The `rattle` Agent Skill in anthropics/rattle (`skills/rattle/SKILL.md`).
