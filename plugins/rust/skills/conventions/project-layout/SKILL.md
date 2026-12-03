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

## Rules

- One package: logic in `lib.rs`, a thin `main.rs` (RS002: only imports, module declarations, `main` and `run`). Split into a workspace only for a concrete reason (compile parallelism, isolating a heavy dependency, a second binary, publishing), by subsystem, never by layer.
- Workspace crates sit flat in `crates/<crate-name>/`, each folder named exactly as its crate; only published crates take the project prefix (RS107).
- A crate with I/O boundaries has a `domain` module whose areas hold their model, port traits (`ports.rs`) and use cases (`service.rs`). Adapters are top-level modules named for what they adapt (`cli`, `sqlite`, `terminal`), never `application` or `infrastructure`. A pure library groups by concept. RS007 checks `domain` names no other top-level module, no I/O module or crate, no clock and no `print!` family; RS008 checks the module names.
- Shared domain vocabulary is a domain module named for its concept (`domain::id`), never a `shared` or `common` bucket (RS008).
- A module with children is `foo.rs` plus `foo/` (clippy `mod_module_files`).
- Items are private by default, `pub(crate)` for sharing inside the crate, `pub` only for exported API, with rustc `unreachable_pub = "warn"`.
- An application gives each item one path and re-exports nothing. A library may `pub use` its API at the crate root and re-export dependency types its API exposes (RS001). No glob imports except `use super::*` in test modules (`wildcard_imports`).
- `main` (or one `run` it calls) is the composition root: it reads input, configuration and the clock, constructs the adapters and passes them to the domain by reference or generic parameter. No dependency-injection container.
- Adapters own their wire and row types and convert them into domain types with `TryFrom` or `From` at the edge; domain types derive no serde traits; wire types carry them (RS007).

See the [testing convention](../testing/SKILL.md) for integration-test layout.

## Check

Check the ownership of logic, item visibility and dependency direction. [Naming](../naming/SKILL.md)
