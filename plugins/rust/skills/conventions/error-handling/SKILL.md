---
name: error-handling
description: Use when using Result or Option, defining Rust error types in a library or at the binary edge, propagating errors, or deciding whether a panic is acceptable.
---

# Rust errors

Owns `Result` and `Option` use, error types in libraries and at the binary edge, propagation, and when a panic is acceptable.

## Agreed

- Each fallible operation returns its own error enum, defined beside it and naming only the outcomes it can
  produce (`FinishError`, `TitleError`). Operations share one only when their outcomes are identical. Why:
  callers see exactly what can fail. Source: Sabrina Jewson, "Modular Errors in Rust"; std `ParseIntError`.
- Error types derive `thiserror::Error`; `anyhow` appears only at the binary's top level (`main`, command
  dispatch) to add context and report. Every error type is `Error + Send + Sync`, with a lowercase `Display`
  message and no trailing punctuation. Why: callers get a designed type; reporting stays at the edge. Source:
  the thiserror and anyhow READMEs, API Guidelines C-GOOD-ERR. `check-rust-standards` checks that `anyhow`
  appears only in a binary or an application's `cli` module (RS003), that each `*Error` type derives `Error`
  and none implements it by hand (RS004), that no message ends in punctuation (RS005) and that boxed errors
  are `Send + Sync` (RS006). Review checks the
  lowercase start, since a message may begin with a proper noun.
- A lower error crosses a layer inside a variant naming what failed, keeping the cause as `#[source]`, via
  `map_err`. Use `#[from]` only when a single call site can produce that source error. Why: a blanket `From`
  adds meaning implicitly and loses which call failed. Source: Jewson; thiserror docs.
- A failure a correct program can meet returns `Result`. A panic is only for a state that cannot occur
  unless the code is wrong, written `expect("why it cannot fail")` or `unreachable!("…")`. `clippy::unwrap_used`
  is denied, with `allow-unwrap-in-tests`. Why: the message records why the state is impossible. Source: the
  Book 9.3. `check-rust-standards` checks the lint settings (RS104, RS105) and that `unreachable!` and
  `panic!` carry a message (RS011).

## Check

For each fallible operation, check that it returns its own `thiserror` enum naming only its outcomes, that `anyhow` stays at the binary's top level, that a lower error crosses a layer inside a variant that keeps it as `#[source]`, and that a panic marks only a state that cannot occur.
