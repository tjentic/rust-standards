---
name: toolchain
description: Use when changing a Rust toolchain pin, edition, Cargo profiles or features, the fmt, Clippy and test gate, packaging or CI.
---

# Rust toolchain

Owns the toolchain pin, edition, cargo profiles and features, the fmt, clippy and test gate, and CI.

## Agreed

- Edition 2024. An application pins an exact toolchain in `rust-toolchain.toml` (`clippy` and `rustfmt`,
  profile `minimal`); a library tracks `channel = "stable"`. Both set `rust-version` to the minor they target.
  Source: ruff, uv and zed pin exactly; tokio and bevy track stable. Checked by `check-rust-standards`
  (RS101–RS103).
- The gate runs locally and in CI on Windows and Ubuntu, using the [Rust style convention](../code-style/SKILL.md).
  Enforced by scaffolded CI. Source: house.
- Crates forbid `unsafe_code`. Enforced by rustc `unsafe_code = "forbid"`, which `check-rust-standards`
  requires with the other lints (RS104). Source: house.
- CI runs `check-rust-standards --root .` from this repository, pinned to a full commit. Source: Tommy,
  2026-12-02.
- Start a new package with the `new-rust-project` generator. Source: house.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Check

For a toolchain, packaging or CI change, check what the selected toolchain runs. Use the project generator for a new package. Use the project's Cargo verification commands.
