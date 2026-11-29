---
name: extension-traits
description: Use when adding a method to a Rust type the crate doesn't own, or writing a helper whose first parameter is a foreign type such as `&str`, `&Path`, `&Row` or `DateTime`.
---

# Write a Rust extension trait

First decide where the behaviour belongs, using case 3 of "Behaviour has a receiver" in [domain design](../../standards/convention/domain-design.md). A type the crate owns takes an inherent method. A foreign value that carries a domain meaning gets a domain newtype. Only behaviour true of every value of the foreign type goes on an extension trait.

Write the trait as the [extension traits convention](../../standards/convention/extension-traits.md) describes: its name, the borrowed receiver, `&self` methods, a name the type won't take, where it is declared and how callers import it. Prefer the library's own trait or crate feature when one does the job. [Dependency selection](../../standards/convention/dependency-selection.md)

When reviewing, check each new free function whose first parameter is a foreign type against the same cases.
