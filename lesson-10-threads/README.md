# Lesson 10: Threads, locks and proving no deadlock

Video: https://www.youtube.com/watch?v=dx78xSWgEe4

A plain `Mutex` needs no proofs, and `lock()` and `join()` need no `unwrap()`, but it may deadlock. A `Mutex<T, Leveled>` gives each lock a level, a ghost argument of `Mutex::with_level` set in `proofs/Invariants.antt`. You prove that locks are taken from the highest level to the lowest and that each guard is dropped or unlocked. Only a program whose `main` is `#[total]` is proved free of deadlock, and such a `main` can't read or write.

- `mutex.rt`: written for this class. A plain `Mutex` with no `unwrap()`.
- `counter_excerpt.rt`: `count` and the contract of `count_on_two_threads` from Anthropic's `counter` program. Two threads each count 50 times, and the result is proved to be exactly 200.

Dropping a `JoinHandle` detaches its thread, and a `Relaxed` atomic acts as an acquire or a release.

These files have not been built or checked with Bazel here. Read the full program, with its `counters` module and proofs, in Anthropic's repo.

## Homework

Read `rattle/tests/programs/counter` and find where the lock's level is given.

## Source

`rattle/docs/GUIDE.md` and `rattle/docs/REFERENCE.md` (Threads), and `rattle/tests/programs/counter`.
