# Rattle class

A free video class on [Rattle](https://github.com/anthropics/rattle), the Rust-like language Anthropic released on December 17, 2026. In Rattle a function can carry a contract, and the build proves the code meets it, down to the x86 bytes the processor runs.

Each lesson is a short vertical video with captions and homework. This repo holds the code from each one.

Playlist: https://www.youtube.com/playlist?list=PLcZtAXk0yElk

| # | Lesson | Video | Code |
|---|---|---|---|
| 1 | Your first contract | [watch](https://www.youtube.com/watch?v=9KBjixLEvgY) | [lesson-01-first-contract](./lesson-01-first-contract) |
| 2 | Proving loops with invariants and measures | [watch](https://www.youtube.com/watch?v=Fxbv2weFdcI) | [lesson-02-proving-loops](./lesson-02-proving-loops) |
| 3 | requires, &mut and reading open goals | [watch](https://www.youtube.com/watch?v=9iYx1yGS22M) | [lesson-03-requires-mut](./lesson-03-requires-mut) |
| 4 | Types with invariants and models | [watch](https://www.youtube.com/watch?v=6h4ze8WB_44) | [lesson-04-types](./lesson-04-types) |
| 5 | Lemmas by induction | [watch](https://www.youtube.com/watch?v=7tM4GddeSPg) | [lesson-05-lemmas](./lesson-05-lemmas) |
| 6 | Operators need proofs | [watch](https://www.youtube.com/watch?v=xNERbQ_mUg4) | [lesson-06-operators](./lesson-06-operators) |
| 7 | A whole crate, from Bazel file to passing build | [watch](https://www.youtube.com/watch?v=c8cxEcXd3qs) | [lesson-07-whole-crate](./lesson-07-whole-crate) |
| 8 | Starting from Rust with the Rust dialect | [watch](https://www.youtube.com/watch?v=vQFTYtEPIk8) | [lesson-08-rust-dialect](./lesson-08-rust-dialect) |
| 9 | Printing, IO and unconfined code | [watch](https://www.youtube.com/watch?v=ufKyQkhadq4) | [lesson-09-io](./lesson-09-io) |
| 10 | Threads, locks and proving no deadlock | [watch](https://www.youtube.com/watch?v=dx78xSWgEe4) | [lesson-10-threads](./lesson-10-threads) |

## Before you start

Rattle is a research preview. Anthropic says it is not maintained or security audited, and it supports x86-64 Linux without glibc only. Use it for learning, not production.

Lessons 1 to 6 hold the snippets shown in each video. Lesson 7 is a complete crate, as given in Anthropic's Rattle skill. None of this code has been built or checked with Bazel in this repo, so check it against your own Rattle checkout.

## Credit

The code comes from Anthropic's Rattle guide, reference and Agent Skills (Apache 2.0). See [NOTICE](./NOTICE).
