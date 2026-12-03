---
name: error-handling
description: Use when using Result or Option, defining Rust error types in a library or at the binary edge, propagating errors, or deciding whether a panic is acceptable.
---

# Rust errors

Owns `Result` and `Option` use, error types in libraries and at the binary edge, propagation, and when a panic is acceptable.

- Give each fallible operation its own error enum, defined beside it, naming only the outcomes it can produce (`FinishError`, `TitleError`). Share one only between operations whose outcomes are identical.
- Derive `thiserror::Error`; use `anyhow` only at the binary's top level (`main`, command dispatch). Make every error type `Error + Send + Sync`, with a lowercase `Display` message and no trailing punctuation. `check-rust-standards` checks `anyhow` placement (RS003), that each `*Error` derives `Error` (RS004), message punctuation (RS005) and `Send + Sync` boxes (RS006); review checks the lowercase start, allowing a leading proper noun.
- Carry a lower error across a layer with `map_err` into a variant naming what failed, keeping the cause as `#[source]`. Use `#[from]` only when a single call site can produce that source error.
- Return `Result` for a failure a correct program can meet. Panic only for a state that cannot occur unless the code is wrong, with `expect("why it cannot fail")` or `unreachable!("…")`. `clippy::unwrap_used` is denied, with `allow-unwrap-in-tests` (RS104, RS105); `unreachable!` and `panic!` carry a message (RS011).

## Check

Check each operation's error enum, how lower errors cross layers, and that each panic says why it cannot occur.
