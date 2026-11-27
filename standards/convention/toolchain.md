# Rust toolchain

Owns the toolchain pin, edition, cargo profiles and features, the fmt, clippy and test gate, and CI.

## Agreed

- Edition 2024. An application pins an exact toolchain in `rust-toolchain.toml` (`clippy` and `rustfmt`,
  profile `minimal`); a library tracks `channel = "stable"`. Both set `rust-version` to the minor they target.
  Source: ruff, uv and zed pin exactly; tokio and bevy track stable.
- The gate runs locally and in CI on Windows and Ubuntu, using the [Rust style convention](code-style.md).
  Enforced by scaffolded CI. Source: house.
- Crates forbid `unsafe_code`. Enforced by rustc `unsafe_code = "forbid"`. Source: house.
- Start a new package with [the project generator](../tool/new-rust-project.md). Source: house.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```
