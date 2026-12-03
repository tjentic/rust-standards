---
name: extension-traits
description: Use when adding a method to a Rust type the crate doesn't own, or writing a helper whose first parameter is a foreign type such as `&str`, `&Path`, `&Row` or `DateTime`.
---

# Rust extension traits

Owns how an extension trait is written: its form, name, receiver, methods, visibility and scope.

[Domain design](../domain-design/SKILL.md#shared-behaviour) owns when behaviour belongs on one. First decide where the behaviour belongs, by case 3 of "Behaviour has a receiver": a crate-owned type takes an inherent method, a foreign value with a domain meaning gets a domain newtype, and only behaviour true of every value of the foreign type goes on an extension trait.

- Write a crate-private extension of one type as an `impl` block under `easy-ext`'s `#[ext(<Type>Ext)]` (`cargo add easy-ext` if missing). Hand-write the trait and impl only where `#[ext]` cannot express it: an exported trait, one trait for several types, a blanket impl (`impl<T: Stream + ?Sized> StreamExt for T`) or a sealed trait.
- Always name the trait `<Type>Ext` for the foreign type it extends (`PathExt`, `RowExt`, `DateTimeExt`), one per foreign type per module.
- Extend the borrowed form (`impl str`, `impl Path`, `impl<T> [T]`, `impl Row<'_>`); owned values reach it through auto-deref.
- Methods take `&self`. A conversion into a type (not an associated constructor such as `DateTime::from_stored(text)`) is a method on the source value (`row.time("started_at")`) or the library's own trait (`FromStr`, `FromSql`, `Deserialize`).
- Name a method for the crate's meaning, a name the type neither has nor may get (`stamp`, not `to_rfc3339`); inherent methods win resolution, so an upstream addition would silently bypass the extension.
- Leave the block private in the module whose code calls it (child modules see it). Once a module outside that tree needs it, move it to the module that owns the concept as `pub(crate) impl`. An exported extension trait is hand-written and sealed. Callers import it by name (`use crate::sqlite::RowExt;`), never through a glob or prelude ([project layout](../project-layout/SKILL.md)).
- Add only behaviour true of every value of the type in that scope: every row of the workflow database stores times as RFC 3339 text, so `RowExt::time` holds for all.
- Prefer the library's own trait or crate feature when it does the job. [Dependency selection](../dependency-selection/SKILL.md)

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

`check-rust-standards` checks each `#[ext]` block's name, that it extends `str`, `Path`, `[T]`, `OsStr` or `CStr` rather than owned forms, and that no method takes `self` by value or no `self` (RS010). Review checks other owned types and `&mut self`.

When reviewing, check each new free function whose first parameter is a foreign type against the receiver cases, and each hand-written trait-and-impl pair against `#[ext]`.

## Check

Check whether a method on, or helper taking, a foreign type belongs on an extension trait, and that it follows the rules above.
