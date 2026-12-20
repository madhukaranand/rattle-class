# Lesson 6: Operators need proofs

Video: https://www.youtube.com/watch?v=xNERbQ_mUg4

Rattle doesn't check overflow or bounds at run time. Each operator creates a proof obligation instead.

| You write | You prove |
|---|---|
| `a + b`, `a - b`, `a * b`, `-a` | It doesn't overflow. |
| `a / b`, `a % b` | `b` isn't zero and the quotient doesn't overflow. |
| `a << n`, `a >> n` | `n` isn't negative and is less than the number of bits in `a`. |
| `a[i]` | `i` is in bounds. |
| `&a[i..j]` | The range is in bounds. |
| `n as u8` | The number fits. |
| Arithmetic on `f32` or `f64` | The result isn't NaN. |

- `half_sum.rt`: the guide's `prove!` example, written for this class as a whole function
- `get.rt`: written for this class; a `requires` passes the bounds check to the caller

Use `wrapping_add` for wrapping on purpose. A `usize` may have 32 bits unless the crate has `#![targets("x86_64-linux")]`. A panic aborts the process with no unwinding.

These are the snippets shown in the video, not a complete crate. They have not been built or checked with Bazel here. For a full crate you can build, see [lesson 7](../lesson-07-whole-crate).

## Homework

Find the `requires` that makes `mid(lo, hi) = lo + (hi - lo) / 2` safe for `usize`.

## Source

`rattle/docs/GUIDE.md`, section The language.
