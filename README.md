# Rust standards

Apply these conventions when writing or reviewing a Rust project. Start new
packages with the shared project generator. A project can select the conventions
independently of its coding agent.

## Using the conventions

The directory immediately below `standards/` identifies the kind of entry.
A reviewer can find the review criteria in each selected stack with
`standards/convention/*.md`. Read the conventions relevant to the change.

| Convention | What it covers |
| --- | --- |
| [Code style](standards/convention/code-style.md) | Naming, documentation and Clippy policy |
| [Code excerpts](standards/convention/code-excerpts.md) | Quoting Rust source in reviews and explanations |
| [Domain design](standards/convention/domain-design.md) | Values, entities, state transitions and traits |
| [Error handling](standards/convention/error-handling.md) | Operation errors, propagation and panics |
| [Persistence](standards/convention/persistence.md) | Transactions, migrations, storage errors and real-engine tests |
| [Project layout](standards/convention/project-layout.md) | Crates, modules, visibility and wiring |
| [Testing](standards/convention/testing.md) | Unit and integration test layout |
| [Toolchain](standards/convention/toolchain.md) | Rust edition, toolchain selection, lints and CI |

Claude Code and Codex can use the same optional `apply-rust-standards` skill in
projects that select the plugin. During development the plugin follows `main`.
Use a Git revision when a project needs a reproducible standards selection.
[Agent entry point](skills/apply-rust-standards/SKILL.md)

## Project generator

From this checkout, install the command with `uv tool install .` or run it with
`uv run --locked new-rust-project`. Use Python 3.12 or newer and a Rust toolchain
managed by rustup.

```sh
new-rust-project --name my-tool --destination .
```

The generator supports applications and libraries, a dry run and explicit
toolchain selection. [Generator usage](standards/tool/new-rust-project.md)

## Contributing

Follow the [adoption instruction](standards/instruction/adopting-conventions.md)
when proposing a shared rule. Use the [learning path](standards/guide/learning-path.md)
to choose the next Rust topic to practice.
