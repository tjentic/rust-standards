---
name: testing
description: "Use when writing, changing or reviewing Rust tests: #[test] functions, integration tests under tests/, their names, fixtures and layout."
---

# Rust testing

Owns unit and integration tests, their naming and layout, and fixtures.

Put unit tests in a `#[cfg(test)] mod tests` at the bottom of the file they test, and integration tests in one binary, `tests/it/main.rs`, with a module per area (RS009).

## Check

Check where each new test sits.
