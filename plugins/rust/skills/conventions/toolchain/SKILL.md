---
name: toolchain
description: Use when changing a Rust toolchain pin, edition, Cargo profiles or features, the fmt, Clippy and test gate, packaging or CI.
---

# Rust toolchain

Owns the toolchain pin, edition, cargo profiles and features, the fmt, clippy and test gate, and CI.

- Edition 2024. An application pins an exact toolchain in `rust-toolchain.toml` (`clippy` and `rustfmt`, profile `minimal`); a library tracks `channel = "stable"`. Both set `rust-version` to the minor they target (RS101–RS103).
- The gate runs locally and in CI on Windows and Ubuntu, using the [Rust style convention](../code-style/SKILL.md); scaffolded CI enforces it.
- Crates forbid `unsafe_code` (`unsafe_code = "forbid"`, required by RS104).
- Start a new package with the `new-rust-project` generator.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Check

Check the gate runs the commands above and a new package came from the generator.
