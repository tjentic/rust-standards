---
name: project-layout
description: Use when changing a Rust workspace, crate boundary, module tree, item visibility or where dependencies are wired.
---

# Rust project layout

Owns workspace and crate layout, the module tree, visibility, and where dependencies are wired.

## File structure

```text
Cargo.toml
src/
  lib.rs          # declares the modules
  main.rs         # thin entry point: reads input and the clock, wires adapters, calls the domain
  domain.rs
  domain/
    id.rs         # Id<T>, for IDs the store assigns
    card.rs       # an area's model: Card, Title, Status, CardEvent
    card/
      ports.rs    # traits the area's use cases need
      service.rs  # the area's use cases
  cli.rs          # adapters, each named for what it adapts
  sqlite.rs
tests/
  it/
    main.rs       # the one integration-test binary
```

Split for a concrete reason, the package becomes a workspace:

```text
Cargo.toml        # [workspace] only
crates/
  termboard/      # the binary
  board/          # a subsystem crate, folder named as the crate
```

## Agreed

- One package: logic in `lib.rs`, a thin `main.rs`. Split into a workspace only for a concrete reason (compile
  parallelism, isolating a heavy dependency, a second binary, publishing), by subsystem, never by layer. Why:
  a crate is the compile unit, and a layer chain builds serially. Source: the Book ch. 12; matklad, "Fast Rust
  Builds". `check-rust-standards` checks that `main.rs` holds only imports, module declarations, `main` and
  `run` (RS002).
- Workspace crates sit flat in `crates/<crate-name>/`, each folder named exactly as its crate; only published
  crates take the project prefix. Why: Cargo's crate namespace is flat, and a folder tree drifts from it.
  Source: matklad, "Large Rust Workspaces"; rust-analyzer, zed. Checked by `check-rust-standards` (RS107).
- A crate with I/O boundaries has a `domain` module whose areas hold their model, port traits (`ports.rs`)
  and use cases (`service.rs`). Adapters are top-level modules named for what they adapt (`cli`, `sqlite`,
  `terminal`), never `application` or `infrastructure`. A pure library groups by concept. Why: `domain` is
  the one Rust layer word; everything else is named for what it is. Source: Zero To Production; How To Code
  It hexarch. `check-rust-standards` checks that `domain` names no other top-level module, no I/O module or
  crate, no clock and no `print!` family (RS007), and that no module is named `application` or
  `infrastructure` (RS008).
- Shared domain vocabulary is a domain module named for its concept (`domain::id`), never a `shared` or
  `common` bucket. Why: a bucket name says nothing about what it holds. Source: house, by the rule above.
  Checked by `check-rust-standards` (RS008).
- A module with children is `foo.rs` plus `foo/`, enforced by clippy `mod_module_files`. Why: every file is
  named for the module it holds. Source: the Book 7.5.
- Items are private by default, `pub(crate)` for sharing inside the crate, `pub` only for exported API, with
  rustc `unreachable_pub = "warn"`. Why: `pub` then means exported. Source: Effective Rust Item 22; matklad.
- An application gives each item one path, so it re-exports nothing. A library may `pub use` its API at the
  crate root and re-exports dependency types its API exposes. No glob imports except `use super::*` in test
  modules. Why: two paths to one item drift apart. Source: rust-analyzer style guide; the Book 7.4; Effective
  Rust Items 23–24. `check-rust-standards` checks re-exports (RS001); Clippy pedantic's `wildcard_imports`
  checks globs.
- `main` (or one `run` function it calls) is the composition root: it reads input, configuration and the
  clock, constructs the adapters and passes them to the domain by reference or generic parameter. No
  dependency-injection container. Why: the compiler checks the wiring. Source: How To Code It hexarch.
- Adapters own their wire and row types and convert them into domain types with `TryFrom` or `From` at the
  edge; domain types derive no serde traits. Why: wire, storage and model evolve separately. Source: Zero To
  Production ch. 6; hexarch. `check-rust-standards` checks that `domain` uses no serde (RS007).

See the [testing convention](../testing/SKILL.md) for integration-test layout.

## Check

For a crate, public API or module change, check the ownership of the logic, item visibility and dependency direction. [Naming](../naming/SKILL.md)
