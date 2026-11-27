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

Run the [Rust gate](../convention/toolchain.md) from the generated project.
