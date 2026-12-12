---
name: toolchain
description: Use when starting a Rust package, running or changing the fmt, Clippy and test gate, or editing or reviewing Cargo.toml profiles, features or edition, rust-toolchain.toml, Clippy or rustfmt configuration, or Rust CI.
---

# Rust toolchain

Owns the toolchain pin, edition, cargo profiles and features, the fmt, clippy and test gate, and CI.

- Edition 2024. An application pins an exact toolchain in `rust-toolchain.toml` (`clippy` and `rustfmt`, profile `minimal`); a library tracks `channel = "stable"`. Both set `rust-version` to the minor they target (RS101–RS103).
- The gate runs locally and in CI on Windows and Ubuntu, using the [Rust style convention](../code-style/SKILL.md); scaffolded CI enforces it.
- Forbid `unsafe_code` in every crate (`unsafe_code = "forbid"`, RS104).
- Start a new package with the `new-rust-project` generator.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Check

Check that the gate runs these commands and a new package came from the generator.
