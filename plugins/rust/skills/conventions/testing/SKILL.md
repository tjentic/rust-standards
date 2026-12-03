---
name: testing
description: Use when writing or laying out Rust unit or integration tests, their names or fixtures.
---

# Rust testing

Owns unit and integration tests, their naming and layout, and fixtures.

Put unit tests in a `#[cfg(test)] mod tests` at the bottom of the file they test, and integration tests in one binary, `tests/it/main.rs`, with a module per area (RS009).

## Check

Check where each new test sits.
