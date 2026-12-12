---
name: project-layout
description: Use when adding, removing, renaming, moving, splitting or merging a Rust file, module, crate or workspace member, changing pub visibility or mod declarations, or deciding where dependencies are wired.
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

A workspace:

```text
Cargo.toml        # [workspace] only
crates/
  termboard/      # the binary
  board/          # a subsystem crate, folder named as the crate
```

## Rules

- Keep one package: logic in `lib.rs`, a thin `main.rs` (RS002: only imports, module declarations, `main` and `run`). Split into a workspace only for a concrete reason (compile parallelism, isolating a heavy dependency, a second binary, publishing), by subsystem, not by layer.
- Put workspace crates flat in `crates/<crate-name>/`, each folder named exactly as its crate; only published crates take the project prefix (RS107).
- Give a crate with I/O boundaries a `domain` module whose areas hold their model, port traits (`ports.rs`) and use cases (`service.rs`). Make adapters top-level modules named for what they adapt (`cli`, `sqlite`, `terminal`), not `application` or `infrastructure`. Group a pure library by concept. RS007 checks `domain` names no other top-level module, no I/O module or crate, no clock and no `print!` family; RS008 checks the module names.
- Put shared domain vocabulary in a domain module named for its concept (`domain::id`), not a `shared` or `common` bucket (RS008).
- Write a module with children as `foo.rs` plus `foo/` (clippy `mod_module_files`).
- Make items private by default, `pub(crate)` for sharing inside the crate and `pub` only for exported API, with rustc `unreachable_pub = "warn"`.
- In an application, give each item one path and re-export nothing. A library may `pub use` its API at the crate root and re-export dependency types its API exposes (RS001). Import by name, with a glob only for `use super::*` in test modules (`wildcard_imports`).
- Make `main`, or one `run` it calls, the composition root: it reads input, configuration and the clock, constructs the adapters and passes them to the domain by reference or generic parameter, without a dependency-injection container.
- Adapters own their wire and row types and convert them into domain types with `TryFrom` or `From` at the edge; wire types carry the serde derives, domain types none (RS007).

[Testing](../testing/SKILL.md) owns integration-test layout.

## Check

Check the ownership of logic, item visibility and dependency direction. [Naming](../naming/SKILL.md)
