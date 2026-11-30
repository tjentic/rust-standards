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

The generator reads the plugin list in the [tjentic marketplace](https://github.com/tjentic/marketplace) to select contributor plugins (`<name>@tjentic`) from the planned files, and installs its pinned repository standards workflow. It needs network access to fetch that list. CI checks selections again as the repository changes. [Repository setup](https://github.com/tjentic/plugin-template#set-up-a-repository)

Repeat `--select PLUGIN` to add a plugin that no planned file selects, using its plain name from the marketplace, such as `--select diesel`. A plugin's dependencies come with it.
