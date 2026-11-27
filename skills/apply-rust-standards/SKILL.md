---
name: apply-rust-standards
description: Apply the project's selected Rust engineering conventions when writing or reviewing Rust, shaping crate boundaries, or configuring Cargo, Clippy and tests.
---

# Apply the Rust standards

Read the applicable conventions under `standards/convention/` in this package.
Respect the project's scope and explicit exceptions.

- For a crate, public API or module change, check the ownership of the logic, item visibility and dependency direction. [Project layout](../../standards/convention/project-layout.md) · [Code style](../../standards/convention/code-style.md)
- For an invariant, state transition or failure path, check which type owns the behavior and how the operation reports its distinct outcomes. [Domain design](../../standards/convention/domain-design.md) · [Error handling](../../standards/convention/error-handling.md)
- For a toolchain, packaging or CI change, check what the selected toolchain runs. Use the project generator for a new package. [Toolchain](../../standards/convention/toolchain.md) · [Project generator](../../standards/tool/new-rust-project.md)
- For a storage change, check transaction ownership, schema lifecycle and real-engine verification. [Persistence](../../standards/convention/persistence.md) · [Testing](../../standards/convention/testing.md)
- For a review with code excerpts, quote the relevant source and identify its location. [Code excerpts](../../standards/convention/code-excerpts.md)

Use the project's Cargo verification commands. When the conventions leave a choice open, describe the options. Shared proposals follow the [adoption instruction](../../standards/instruction/adopting-conventions.md).
