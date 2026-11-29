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
| [Code style](standards/convention/code-style.md) | Type and API naming, documentation and Clippy policy |
| [Code excerpts](standards/convention/code-excerpts.md) | Quoting Rust source in reviews and explanations |
| [Dependency selection](standards/convention/dependency-selection.md) | When to take a dependency and using what it provides |
| [Domain design](standards/convention/domain-design.md) | Values, entities and their restore, state transitions and traits |
| [Error handling](standards/convention/error-handling.md) | Operation errors, propagation and panics |
| [Extension traits](standards/convention/extension-traits.md) | Writing `<Type>Ext` traits with `easy-ext`'s `#[ext]`: naming, receivers, visibility and scope |
| [Persistence](standards/convention/persistence.md) | Transactions, migrations, storage errors and real-engine tests |
| [Project layout](standards/convention/project-layout.md) | Crates, modules, visibility and wiring |
| [Testing](standards/convention/testing.md) | Unit and integration test layout |
| [Toolchain](standards/convention/toolchain.md) | Rust edition, toolchain selection, lints and CI |

### Framework plugins

A project selects the plugin for the persistence library it uses, alongside `rust`. Diesel is the most
widely used Rust ORM and is synchronous; SeaORM is async; SQLx is a query library without an ORM. Each loads its
conventions on startup in the same way and has its own `conventions` skill.

| Plugin | Library | Conventions |
| --- | --- | --- |
| `diesel` | Diesel 2.4 and `diesel_migrations` | [Persistence](plugins/diesel/standards/convention/persistence.md) · [Migrations](plugins/diesel/standards/convention/migrations.md) |
| `seaorm` | SeaORM 2 and `sea-orm-migration` | [Persistence](plugins/seaorm/standards/convention/persistence.md) · [Migrations](plugins/seaorm/standards/convention/migrations.md) |
| `sqlx` | SQLx 0.9 and `sqlx-cli` | [Persistence](plugins/sqlx/standards/convention/persistence.md) · [Migrations](plugins/sqlx/standards/convention/migrations.md) |

Install one the same way as `rust`, for example `claude plugin install seaorm@tjentic-rust --scope project`.
A framework's conventions belong in this repository as a plugin under `plugins/<name>/`, listed in both
marketplace files with a relative source; never in a repository of their own.

### Load the conventions in an agent session

This repository publishes the `tjentic-rust` marketplace for both hosts. Trusted projects generated with `new-rust-project` declare the marketplace and select its plugin in both native project settings. Claude Code can install it with `claude plugin marketplace add tjentic/rust-standards` and `claude plugin install rust@tjentic-rust --scope project` from the project.

Enable the `rust` plugin for the project to load the full Rust conventions on startup and resume. The bundled `SessionStart` hooks read the Markdown from the installed package using the packaged launcher and Python 3 on PATH. On Windows, Codex also uses the `pythonw` executable supplied with Python. They send the files in groups that fit the native hook output limit.

- **Claude Code.** Install from your registered marketplace in the intended checkout with `claude plugin install rust@tjentic-rust --scope local`, then open a session.
- **Codex.** Install from your registered marketplace. For project-only use, set `enabled = false` under `[plugins."rust@tjentic-rust"]` in the user config and `enabled = true` under the same table in the trusted project's `.codex/config.toml`. Review the plugin hooks when prompted or through `/hooks` before starting or resuming a session.

Use `rust:conventions` for implementation guidance. For a PR or working change, use [the shared `dev:review` skill](https://github.com/tjentic/dev-standards) to review the whole change against its adopted standards. Teams that select individual convention files for checked-in project instructions can continue using their pinned paths. [Agent entry point](skills/conventions/SKILL.md)

When upgrading from the previous plugin name, change your marketplace entry and project settings from `rust-standards` to `rust`, then reinstall from the same repository.

During development the plugin follows `main`. Use a Git revision for a reproducible selection.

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
when proposing a shared rule. The [concept map](standards/guide/concepts.toml)
lists the Rust topics to learn in teaching order, and the
[teaching guide](standards/guide/teaching.md) says how they are taught. The
[learning plugin](https://github.com/tjentic/learning-standards) teaches from them
and keeps your record; `learning check standards/guide/concepts.toml` validates the map.

## Updating plugin hooks

Edit the shared command registrations in `hooks/hooks.json`, or `plugins/<name>/hooks/hooks.json` for a framework plugin. The generated Codex configuration and its Windows helper live together in `.codex-plugin/`. From the `plugin-tools` checkout at the revision pinned in CI, run `python bundle.py /path/to/this-plugin` for the root and each `plugins/<name>`, and commit the generated bundles. CI checks the launcher and both native manifests against that revision.
