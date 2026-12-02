---
name: testing
description: Use when writing or laying out Rust unit or integration tests, their names or fixtures.
---

# Rust testing

Owns unit and integration tests, their naming and layout, and fixtures.

## Agreed

- Unit tests sit in a `#[cfg(test)] mod tests` at the bottom of the file they test. Integration tests form
  one binary, `tests/it/main.rs`, with a module per area. Why: one binary links the crate once. Source: the
  Book 11.3; matklad, "Delete Cargo Integration Tests". Checked by `check-rust-standards` (RS009).
