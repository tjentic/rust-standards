---
name: extension-traits
description: Use when writing or reviewing a Rust helper or free function whose first parameter is a foreign type such as &str, &Path, &Row or DateTime, or adding a method to a type the crate doesn't own.
---

# Rust extension traits

Owns how an extension trait is written: its form, name, receiver, methods, visibility and scope.

[Domain design](../domain-design/SKILL.md#shared-behaviour) owns whether behaviour belongs on one: only behaviour true of every value of a foreign type does, after a crate-owned type's inherent method and a domain newtype.

- Write a crate-private extension of one type as an `impl` block under `easy-ext`'s `#[ext(<Type>Ext)]` (`cargo add easy-ext` if missing). Hand-write the trait and impl only where `#[ext]` can't express it: an exported trait, one trait for several types, a blanket impl (`impl<T: Stream + ?Sized> StreamExt for T`) or a sealed trait.
- Name the trait `<Type>Ext` for the foreign type it extends (`PathExt`, `RowExt`, `DateTimeExt`), one per foreign type per module.
- Extend the borrowed form (`impl str`, `impl Path`, `impl<T> [T]`, `impl Row<'_>`); owned values reach it through auto-deref.
- Take `&self`. Write a conversion into a type as a method on the source value (`row.time("started_at")`) or the library's own trait (`FromStr`, `FromSql`, `Deserialize`); an associated constructor such as `DateTime::from_stored(text)` is not a conversion method.
- Name a method for the crate's meaning, a name the type neither has nor may get (`stamp`, not `to_rfc3339`).
- Keep the block private in the module whose code calls it (child modules see it). Once a module outside that tree needs it, move it to the module owning the concept as `pub(crate) impl`. Hand-write and seal an exported extension trait. Import it by name from its owning module (`use crate::sqlite::RowExt;`) ([project layout](../project-layout/SKILL.md)).
- Add only behaviour true of every value of the type in that scope: every row of the workflow database stores times as RFC 3339 text, so `RowExt::time` holds for all.
- Use the library's own trait or crate feature when it does the job. [Dependency selection](../dependency-selection/SKILL.md)

```rust
#[ext(RowExt)]
impl Row<'_> {
    fn time(&self, name: &'static str) -> Result<DateTime<Utc>, ReadError> { … }
}
// row.time("started_at")?   not   time("started_at", &column::<String>(row, "started_at")?)?
```

`check-rust-standards` checks each `#[ext]` block's name, that it extends `str`, `Path`, `[T]`, `OsStr` or `CStr` rather than an owned form, and that no method takes `self` by value or no `self` (RS010). Review checks other owned types and `&mut self`.

## Check

Check each new free function whose first parameter is a foreign type against the receiver cases, and each hand-written trait-and-impl pair against `#[ext]`.
