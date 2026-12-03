---
name: extension-traits
description: Use when adding a method to a Rust type the crate doesn't own, or writing a helper whose first parameter is a foreign type such as `&str`, `&Path`, `&Row` or `DateTime`.
---

# Rust extension traits

Owns how an extension trait is written: its form, name, receiver, methods, visibility and scope.
[Domain design](../domain-design/SKILL.md#shared-behaviour) owns when behaviour belongs on one.

## Agreed

- Write a crate-private extension of one type as an `impl` block under the `easy-ext` crate's
  `#[ext(<Type>Ext)]`. The macro generates the trait and its impl, so each method and its
  documentation are written once. Hand-write the trait and impl only where `#[ext]` cannot express it: an
  exported trait, one trait implemented for several types, a blanket impl over a bound
  (`impl<T: Stream + ?Sized> StreamExt for T`) or a sealed trait. Why: a hand-written trait states every
  signature twice, in the trait and in the impl, and the two must change together. `easy-ext` is maintained
  and has no runtime dependencies; `extend`, the older alternative, has had no release since 2023. Source:
  `easy-ext` docs; Tommy, 2026-11-29.
- Always name the trait, as `<Type>Ext` for the foreign type it extends (`PathExt`, `RowExt`, `DateTimeExt`),
  with one per foreign type per module. Without a name the macro generates one that appears nowhere in the
  source, so no other module can import the trait and no reader can find it.
  Source: RFC 445; std `std::os::unix::ffi::OsStrExt`; `futures::StreamExt`; Tommy, 2026-11-29.
- Extend the borrowed form (`impl str`, `impl Path`, `impl<T> [T]`, `impl Row<'_>`), so owned values
  (`String`, `PathBuf`, `Vec<T>`) reach it through auto-deref. Why: one impl serves both forms. Source: std
  implements `OsStrExt` on `OsStr`.
- Methods take `&self`. No associated constructors such as `DateTime::from_stored(text)`. A conversion into a
  type is a method on the source value (`row.time("started_at")`) or the library's own trait (`FromStr`,
  `FromSql`, `Deserialize`). Why: a constructor on the type's path reads as the library's API and hides where
  it comes from. Source: Tommy, 2026-11-29.
- Never reuse a name the type has or is likely to get. Inherent methods win method resolution, so an upstream
  addition with the same name silently bypasses the extension. Name the crate's meaning (`stamp`, not
  `to_rfc3339`). Source: the Reference, method-call expressions.
- Leave the block private in the module whose code calls it; its child modules see private items. Once a
  module outside that tree needs it, move it to the module that owns the concept as `pub(crate) impl`. An
  exported extension trait is hand-written and sealed. Callers import it by name (`use crate::sqlite::RowExt;`),
  never through a glob or a prelude. Why: a reader can trace each method to its import, and sealing keeps the
  trait free to grow. Source: API Guidelines C-SEALED; [project layout](../project-layout/SKILL.md) on glob imports;
  Tommy, 2026-11-29.
- Add only behaviour true of every value of the type in that scope. Every row of the workflow database stores
  times as RFC 3339 text, so `RowExt::time` holds for all of them. When only some values carry the meaning,
  use a domain newtype (domain design, "Behaviour has a receiver", case 2). Why: every value in scope gets the
  method. Source: Tommy, 2026-11-29.
- Prefer the library's own trait or crate feature when it does the job; see
  [dependency selection](../dependency-selection/SKILL.md). Source: Tommy, 2026-11-29.

From a workflow listener's `src/sqlite.rs`:

```rust
use easy_ext::ext;

/// Timestamps as the workflow database stores them.
#[ext(DateTimeExt)]
impl DateTime<Utc> {
    /// The stored text.
    fn stamp(&self) -> String {
        self.to_rfc3339_opts(SecondsFormat::AutoSi, true)
    }
}

/// Typed reads of a workflow database row.
#[ext(RowExt)]
impl Row<'_> {
    fn column<T: FromSql>(&self, name: &str) -> Result<T, ReadError> { … }
    fn time(&self, name: &'static str) -> Result<DateTime<Utc>, ReadError> { … }
}

// child module:  use super::RowExt;
// call sites:    row.time("started_at")?   session.started_at().stamp()
// not:           time("started_at", &column::<String>(row, "started_at")?)?   stamp(session.started_at())
```

`check-rust-standards` checks each `#[ext]` block's name, that it extends `str`, `Path`, `[T]`, `OsStr` or
`CStr` rather than their owned forms, and that no method takes `self` by value or no `self` at all (RS010).
Review checks other owned types and `&mut self`.

## Write one

First decide where the behaviour belongs, using case 3 of "Behaviour has a receiver" in [domain design](../domain-design/SKILL.md). A type the crate owns takes an inherent method. A foreign value that carries a domain meaning gets a domain newtype. Only behaviour true of every value of the foreign type goes on an extension trait.

Write a crate-private extension of one type as an `impl` block under `easy-ext`'s `#[ext(<Type>Ext)]`, adding the crate with `cargo add easy-ext` if the package lacks it. Hand-write the trait and impl only for an exported, sealed, blanket or multi-type trait. The rules above give the name, the borrowed receiver, `&self` methods, a name the type won't take, the block's visibility and how callers import it. Prefer the library's own trait or crate feature when one does the job. [Dependency selection](../dependency-selection/SKILL.md)

```rust
use easy_ext::ext;

/// Paths placed in a project.
#[ext(PathExt)]
impl Path {
    /// This path with symlinks resolved in its longest existing prefix.
    fn resolve(&self) -> Option<PathBuf> { … }
}
```

When reviewing, check each new free function whose first parameter is a foreign type against the same cases, and each hand-written trait-and-impl pair against `#[ext]`.

## Check

For a method on a type the crate doesn't own, or a free helper taking one, check whether it belongs on an extension trait and how to write it.
