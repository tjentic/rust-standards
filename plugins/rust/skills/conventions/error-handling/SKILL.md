---
name: error-handling
description: Use when using Result or Option, defining Rust error types in a library or at the binary edge, propagating errors, or deciding whether a panic is acceptable.
---

# Rust errors

Owns `Result` and `Option` use, error types in libraries and at the binary edge, propagation, and when a panic is acceptable.

- Each fallible operation returns its own error enum, defined beside it and naming only the outcomes it can produce (`FinishError`, `TitleError`). Operations share one only when their outcomes are identical.
- Error types derive `thiserror::Error`; `anyhow` appears only at the binary's top level (`main`, command dispatch). Every error type is `Error + Send + Sync`, with a lowercase `Display` message and no trailing punctuation. `check-rust-standards` checks `anyhow` placement (RS003), that each `*Error` derives `Error` (RS004), message punctuation (RS005) and `Send + Sync` boxes (RS006); review checks the lowercase start, since a message may begin with a proper noun.
- A lower error crosses a layer inside a variant naming what failed, keeping the cause as `#[source]`, via `map_err`. Use `#[from]` only when a single call site can produce that source error.
- A failure a correct program can meet returns `Result`. A panic is only for a state that cannot occur unless the code is wrong, written `expect("why it cannot fail")` or `unreachable!("…")`. `clippy::unwrap_used` is denied, with `allow-unwrap-in-tests` (RS104, RS105); `unreachable!` and `panic!` carry a message (RS011).

## Check

Check each operation's error enum, how lower errors cross layers and that each panic states why it cannot occur.
