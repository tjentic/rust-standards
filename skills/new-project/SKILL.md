---
name: new-project
description: Use when starting a new Rust application or library with the new-rust-project generator.
---

# New Rust project

Run `new-rust-project` from an installed package or from the standards checkout.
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
Git initialization is a separate step.

Run the [Rust gate](../toolchain/SKILL.md) from the generated project.

The generator uses the shared standards catalog to select contributor plugins from the planned files and installs its pinned repository standards workflow. CI checks selections again as the repository changes. [Repository setup](https://github.com/tjentic/plugin-template#set-up-a-repository)

Pass `--catalog PATH` to generate a project with your own policy. The generator copies that catalog into the new repository for CI. Repeat `--select ENTRY` for additional explicit selections.
