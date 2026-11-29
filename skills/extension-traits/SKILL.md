---
name: extension-traits
description: Use when adding a method to a Rust type the crate doesn't own, or writing a helper whose first parameter is a foreign type such as `&str`, `&Path`, `&Row` or `DateTime`.
---

# Write a Rust extension trait

First decide where the behaviour belongs, using case 3 of "Behaviour has a receiver" in [domain design](../../standards/convention/domain-design.md). A type the crate owns takes an inherent method. A foreign value that carries a domain meaning gets a domain newtype. Only behaviour true of every value of the foreign type goes on an extension trait.

Write a crate-private extension of one type as an `impl` block under `extend`'s `#[ext(name = <Type>Ext)]`, adding the crate with `cargo add extend` if the package lacks it. Hand-write the trait and impl only for an exported, sealed, blanket or multi-type trait. The [extension traits convention](../../standards/convention/extension-traits.md) gives the name, the borrowed receiver, `&self` methods, a name the type won't take, the block's visibility and how callers import it. Prefer the library's own trait or crate feature when one does the job. [Dependency selection](../../standards/convention/dependency-selection.md)

```rust
use extend::ext;

/// Paths placed in a project.
#[ext(name = PathExt)]
impl Path {
    /// This path with symlinks resolved in its longest existing prefix.
    fn resolve(&self) -> Option<PathBuf> { … }
}
```

When reviewing, check each new free function whose first parameter is a foreign type against the same cases, and each hand-written trait-and-impl pair against `#[ext]`.
