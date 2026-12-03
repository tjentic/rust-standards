---
name: testing
description: Use when writing or laying out Rust unit or integration tests, their names or fixtures.
---

# Rust testing

Unit tests sit in a `#[cfg(test)] mod tests` at the bottom of the file they test. Integration tests form one binary, `tests/it/main.rs`, with a module per area (RS009).
