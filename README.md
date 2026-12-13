# Rust standards

Apply these conventions when writing or reviewing a Rust project. Start new
packages with the shared project generator. A project can select the conventions
independently of its coding agent.

## Using the conventions

Each convention lives in full in the skill that applies it, so invoking the
skill loads the whole rule. Use the skills relevant to the change.

| Skill | What it covers |
| --- | --- |
| [`rust:code-style`](plugins/rust/skills/conventions/code-style/SKILL.md) | Formatting, comments, documentation and Clippy policy |
| [`rust:code-excerpts`](plugins/rust/skills/conventions/code-excerpts/SKILL.md) | Quoting Rust source in reviews and explanations |
| [`rust:dependency-selection`](plugins/rust/skills/conventions/dependency-selection/SKILL.md) | When to take a dependency and using what it provides |
| [`rust:design-checklist`](plugins/rust/skills/conventions/design-checklist/SKILL.md) | What a Rust design must decide: crates, modules, domain types, ports, error enums, crates compared and tests |
| [`rust:domain-design`](plugins/rust/skills/conventions/domain-design/SKILL.md) | Values, entities and their restore, state transitions and traits |
| [`rust:error-handling`](plugins/rust/skills/conventions/error-handling/SKILL.md) | Operation errors, propagation and panics |
| [`rust:extension-traits`](plugins/rust/skills/conventions/extension-traits/SKILL.md) | Writing `<Type>Ext` traits with `easy-ext`'s `#[ext]`: naming, receivers, visibility and scope |
| [`rust:naming`](plugins/rust/skills/conventions/naming/SKILL.md) | Type, function, method and module names |
| [`rust:persistence`](plugins/rust/skills/conventions/persistence/SKILL.md) | Transactions, migrations, storage errors and real-engine tests |
| [`rust:project-layout`](plugins/rust/skills/conventions/project-layout/SKILL.md) | Crates, modules, visibility and wiring |
| [`rust:testing`](plugins/rust/skills/conventions/testing/SKILL.md) | Unit and integration test layout |
| [`rust:toolchain`](plugins/rust/skills/conventions/toolchain/SKILL.md) | Rust edition, toolchain selection, lints and CI |

### Framework plugins

A project selects the plugin for the persistence library it uses, alongside `rust`. Diesel is the most
widely used Rust ORM and is synchronous; SeaORM is async; SQLx is a query library without an ORM. Each has two
convention skills: `persistence` and `migrations`.

| Plugin | Library | Conventions |
| --- | --- | --- |
| `diesel` | Diesel 2.4 and `diesel_migrations` | [Persistence](plugins/diesel/skills/conventions/persistence/SKILL.md) · [Migrations](plugins/diesel/skills/conventions/migrations/SKILL.md) |
| `seaorm` | SeaORM 2 and `sea-orm-migration` | [Persistence](plugins/seaorm/skills/conventions/persistence/SKILL.md) · [Migrations](plugins/seaorm/skills/conventions/migrations/SKILL.md) |
| `sqlx` | SQLx 0.9 and `sqlx-cli` | [Persistence](plugins/sqlx/skills/conventions/persistence/SKILL.md) · [Migrations](plugins/sqlx/skills/conventions/migrations/SKILL.md) |

Install one the same way as `rust`, for example `claude plugin install seaorm@tjentic --scope project`.
A framework's conventions belong in this repository as a plugin under `plugins/<name>/`, registered in
`plugins.toml` in [`tommystandards/marketplace`](https://github.com/tommystandards/marketplace/blob/main/plugins.toml) with
`repository = "rust-standards"`, `path = "plugins/<name>"` and `dependencies = ["rust"]`; never in a repository of their own.

### Load the conventions in an agent session

Every tjentic plugin, including `rust` and its framework plugins, is installed from one marketplace, `tommystandards/marketplace`, as `<name>@tjentic`, at the commit it pins. This repository publishes no marketplace of its own. Trusted projects generated with `new-rust-project` declare that marketplace and select `rust@tjentic` in both native project settings. For an existing project, run `repo-standards apply . --select rust` from [plugin-template](https://github.com/tommystandards/plugin-template#set-up-a-repository).

Each client lists every convention skill by its description, and the agent invokes the one for the subject at hand, such as `rust:error-handling`. This plugin ships no hooks.

- **Claude Code.** Register the marketplace with `claude plugin marketplace add tommystandards/marketplace`, then install in the intended checkout with `claude plugin install rust@tjentic --scope local` and open a session.
- **Codex.** Register the marketplace with `codex plugin marketplace add tommystandards/marketplace`, then run `codex plugin add rust@tjentic`. For project-only use, set `enabled = false` under `[plugins."rust@tjentic"]` in the user config and `enabled = true` under the same table in the trusted project's `.codex/config.toml`.

For a PR or working change, use [the shared `dev:review` skill](https://github.com/tommystandards/dev-standards) to review the whole change against its adopted standards. Teams that select individual convention files for checked-in project instructions can pin each skill's `SKILL.md` path instead.

When upgrading from the old per-repository marketplace (`rust@tjentic-rust`), run `repo-standards apply . --select rust` to replace it with `rust@tjentic`, then reinstall from `tommystandards/marketplace`.

A project or client set up before 13 Dec 2026 names `tjentic/marketplace` or `tjentic/plugin-template`. Move it to the new home:

- **A project.** Run `repo-standards apply . --workflow` from plugin-template's current `main`. It rewrites the marketplace address in both clients' settings and a generated `repository-standards.yml` caller.
- **Claude Code.** Run `claude plugin marketplace remove tjentic`, then `claude plugin marketplace add tommystandards/marketplace`.
- **Codex.** Run `codex plugin marketplace remove tjentic`, then `codex plugin marketplace add tommystandards/marketplace`.

The marketplace pins the commit each client installs, so a selection is reproducible and a project never names a version.

## Project generator

From this checkout, install the command with `uv tool install .` or run it with
`uv run --locked new-rust-project`. Use Python 3.14 or newer and a Rust toolchain
managed by rustup. The generator fetches the tjentic plugin list, so it needs network access.

The destination must be an existing parent directory. The generator creates one
new child directory per project.

```sh
new-rust-project --name my-tool --destination .
new-rust-project --name my-tool --destination . --dry-run
new-rust-project --lib --name my-library --description "Library summary" --destination .
```

An application has a thin binary and an empty library module, with the exact
toolchain reported by `rustc +stable --version` unless you supply
`--toolchain X.Y.Z`. A library uses the stable channel and the selected minor as
its minimum Rust version. Both have the agreed Cargo lints, rustfmt, Clippy and
Windows and Ubuntu CI. They include shared Codex and Claude Code instructions.
Git initialization is a separate step. Run the
[`rust:toolchain`](plugins/rust/skills/conventions/toolchain/SKILL.md) gate from the generated project.

The generator reads the plugin list in the [tjentic marketplace](https://github.com/tommystandards/marketplace) to select contributor plugins (`<name>@tjentic`) from the planned files, and installs its pinned repository standards workflow. It needs network access to fetch that list. CI checks selections again as the repository changes. [Repository setup](https://github.com/tommystandards/plugin-template#set-up-a-repository)

Repeat `--select PLUGIN` to add a plugin that no planned file selects, using its plain name from the marketplace, such as `--select diesel`. A plugin's dependencies come with it.

## Standards checker

`check-rust-standards` checks a Rust project against the conventions that need no judgment and prints
one `path:line: RULE message` line per breach. It exits 1 when it finds any and 2 when it cannot read the
project. It reads every Cargo package under `--root` that Git does not ignore, and follows each crate's
`mod` declarations from its library, binaries and integration tests. It is written in Rust, parses with
`syn`, and lives in [`crates/check-rust-standards`](crates/check-rust-standards).

```sh
cargo install --locked --git https://github.com/tommystandards/rust-standards.git --rev <commit> check-rust-standards
check-rust-standards --root .
```

Installing needs Rust 1.100 or newer, the checker's own `rust-version`. rustup picks the toolchain from the folder you run it in, so a project that pins an older one installs it with `cargo +stable install ...` instead.

It skips Cargo's build output and any checkout nested inside the root, such as a Git worktree, and reads a workspace's members from its `members` and `exclude`. A path dependency Cargo adds to a workspace without listing it in `members` is read as its own project.

Pin `<commit>` to a full commit of this repository in CI. A rule that Clippy or rustc can check is left to
it, and the checker checks that the lint table turns it on.

| Rule | Checks | Convention |
| --- | --- | --- |
| RS001 | An application has no `pub use`; a library re-exports only at its crate root | [Project layout](plugins/rust/skills/conventions/project-layout/SKILL.md) |
| RS002 | A binary's root holds only imports, module declarations, `main` and one `run` function | [Project layout](plugins/rust/skills/conventions/project-layout/SKILL.md) |
| RS003 | `anyhow` appears only in a binary and an application's `cli` module, never in a library package's dependencies | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS004 | Each `*Error` type derives `Error`, and no type implements `Error` by hand | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS005 | An `#[error]` message ends without punctuation | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS006 | A `Box<dyn Error>` is `Send + Sync` | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS007 | Outside its tests, `domain` names no other top-level module, I/O module or crate, clock, `print!` macro, serde, `Rc`, `RefCell` or `Deref` | [Project layout](plugins/rust/skills/conventions/project-layout/SKILL.md), [domain design](plugins/rust/skills/conventions/domain-design/SKILL.md) |
| RS008 | Outside tests, no module is named `shared`, `common`, `application` or `infrastructure` | [Project layout](plugins/rust/skills/conventions/project-layout/SKILL.md) |
| RS009 | Unit tests are one inline `#[cfg(test)] mod tests` at the bottom of their file; integration tests are modules of `tests/it/main.rs` | [Testing](plugins/rust/skills/conventions/testing/SKILL.md) |
| RS010 | An `#[ext]` block is named `<Type>Ext`, extends `str`, `Path`, `[T]`, `OsStr` or `CStr` rather than its owned form, and every method borrows `self` | [Extension traits](plugins/rust/skills/conventions/extension-traits/SKILL.md) |
| RS011 | `unreachable!` and `panic!` say why | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS012 | A getter has no `get_` prefix | [Naming](plugins/rust/skills/conventions/naming/SKILL.md) |
| RS013 | Diesel's `sql_query` is never given a `format!` string written inline; review checks the rest, including that a statement with an unbindable part is chosen by a `match` over string constants | [Diesel persistence](plugins/diesel/skills/conventions/persistence/SKILL.md) |
| RS101–RS103 | Edition 2024, `rust-version` as a minor, and a `rust-toolchain.toml` pinned exactly for an application and to stable for a library, with Clippy, rustfmt and the minimal profile | [Toolchain](plugins/rust/skills/conventions/toolchain/SKILL.md) |
| RS104 | The lint table sets Clippy `all` and `pedantic`, `unwrap_used`, `mod_module_files`, `module_name_repetitions`, and rustc `unsafe_code`, `unreachable_pub` and, in a library, `missing_docs` | [Code style](plugins/rust/skills/conventions/code-style/SKILL.md), [project layout](plugins/rust/skills/conventions/project-layout/SKILL.md) |
| RS105 | `clippy.toml` or `.clippy.toml` sets `allow-unwrap-in-tests` | [Error handling](plugins/rust/skills/conventions/error-handling/SKILL.md) |
| RS106 | A Git dependency, in any table or `[patch]`, is pinned with a 40-character `rev` | [Dependency selection](plugins/rust/skills/conventions/dependency-selection/SKILL.md) |
| RS107 | A workspace crate sits at `crates/<crate name>` | [Project layout](plugins/rust/skills/conventions/project-layout/SKILL.md) |

## Layout

Every plugin lives at `plugins/<plugin>/`, including the main `rust` plugin, and
keeps its skills in `skills/conventions/<name>/SKILL.md`. Both manifests,
`.claude-plugin/plugin.json` and `.codex-plugin/plugin.json`, list that folder.
The generator is in `src/rust_standards/`, the checker in `crates/check-rust-standards/`, and the learning map is in
`standards/guide/`. [plugin-template](https://github.com/tommystandards/plugin-template#how-a-publisher-is-laid-out)
documents the structure and checks it in CI.

## Contributing

Follow the shared `dev:adopting-conventions` task when proposing a shared rule.
The [concept map](standards/guide/concepts.toml)
lists the Rust topics to learn in teaching order, and the
[teaching guide](standards/guide/teaching.md) says how they are taught. The
[learning plugin](https://github.com/tommystandards/learning-standards) teaches from them
and keeps your record; `learning check standards/guide/concepts.toml` validates the map.
