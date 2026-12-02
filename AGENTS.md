# Working on Rust standards

Read [README.md](README.md). Write each convention in full in the skill that
applies it, `plugins/<plugin>/skills/conventions/<name>/SKILL.md`, with its checks
after the rule. A procedure that needs judgement goes in `skills/tasks/<name>/`
beside it. The `rust` plugin and each framework plugin live under `plugins/`, and
both of a plugin's manifests list its skill folders. `standards/guide/` keeps the
learning map and teaching guide. Use the shared `dev:adopting-conventions` task
for changes to a shared rule, including rules implemented by the generator.

Use Python 3.14 or newer and uv for the generator (plugin-template requires it). Follow the
[pinned Python standards](https://github.com/tjentic/python-standards/tree/8a3bf5a435227cfbc681d20e4a0286e7d8d30887/standards)
when changing its implementation or tests. Apply the
[Rust conventions](plugins/rust/skills/conventions/) to generated Rust projects.

```sh
uv sync --locked
uv run --locked ruff format --check
uv run --locked ruff check
uv run --locked mypy
uv run --locked pytest
uv build
```

The standards checker in `crates/check-rust-standards/` is Rust, built with the toolchain
`rust-toolchain.toml` pins and held to the conventions it checks.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo run --locked --quiet -p check-rust-standards -- --root .
```

## Merging

Until TJentic merges pull requests itself, agents merge their own once the required checks pass: merge the exact head that passed (`gh pr merge <number> --merge --match-head-commit <sha>`), and delete the branch only after the pull request shows `MERGED`. The grant itself is `merge = "agents"` in `.tjentic/config.toml`. Remove this section once TJentic reads that file. Source: Tommy, 2026-11-30.
