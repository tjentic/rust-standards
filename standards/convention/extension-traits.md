# Rust extension traits

Owns how an extension trait is written: its name, receiver, methods, visibility and scope. [Domain design](domain-design.md#shared-behaviour)
owns when behaviour belongs on one.

## Agreed

- Name the trait `<Type>Ext` for the foreign type it extends (`PathExt`, `RowExt`, `DateTimeExt`), with one per
  foreign type per module. Why: the name says which type gains the methods, as in std and the ecosystem.
  Source: RFC 445; std `std::os::unix::ffi::OsStrExt`, `std::os::unix::fs::PermissionsExt`; `itertools::Itertools`;
  `futures::StreamExt`; Tommy, 2026-11-29.
- Implement it on the borrowed form (`str`, `Path`, `[T]`, `Row<'_>`), so owned values (`String`, `PathBuf`,
  `Vec<T>`) reach it through auto-deref. Use a generic blanket impl (`impl<T: AsRef<Path> + ?Sized>`) only when
  callers pass several types. Why: one impl serves both forms. Source: std implements `OsStrExt` on `OsStr`.
- Methods take `&self`. No associated constructors such as `DateTime::from_stored(text)`. A conversion into a
  type is a method on the source value (`row.time("started_at")`) or the library's own trait (`FromStr`,
  `FromSql`, `Deserialize`). Why: a constructor on the type's path reads as the library's API and hides where
  it comes from. Source: Tommy, 2026-11-29.
- Never reuse a name the type has or is likely to get. Inherent methods win method resolution, so an upstream
  addition with the same name silently bypasses the extension. Name the crate's meaning (`stamp`, not
  `to_rfc3339`). Source: the Reference, method-call expressions.
- Declare the trait private in the module whose code calls it; its child modules see private items. Once a
  module outside that tree needs it, move it to the module that owns the concept as `pub(crate)`. An exported
  extension trait is sealed. Callers import it by name (`use crate::sqlite::RowExt;`), never through a glob or
  a prelude. Why: a reader can trace each method to its import, and sealing keeps the trait free to grow.
  Source: API Guidelines C-SEALED; [project layout](project-layout.md) on glob imports; Tommy, 2026-11-29.
- Add only behaviour true of every value of the type in that scope. Every row of the workflow database stores
  times as RFC 3339 text, so `RowExt::time` holds for all of them. When only some values carry the meaning,
  use a domain newtype (domain design, "Behaviour has a receiver", case 2). Why: every value in scope gets the
  method. Source: Tommy, 2026-11-29.
- Prefer the library's own trait or crate feature when it does the job; see
  [dependency selection](dependency-selection.md). Source: Tommy, 2026-11-29.

From TJentic's listener, `src/sqlite.rs`:

```rust
trait DateTimeExt {
    fn stamp(&self) -> String;
}

impl DateTimeExt for DateTime<Utc> {
    fn stamp(&self) -> String {
        self.to_rfc3339_opts(SecondsFormat::AutoSi, true)
    }
}

trait RowExt {
    fn column<T: FromSql>(&self, name: &str) -> Result<T, ReadError>;
    fn time(&self, name: &'static str) -> Result<DateTime<Utc>, ReadError>;
}

impl RowExt for Row<'_> { … }

// call sites: row.time("started_at")?   session.started_at().stamp()
// not:        time("started_at", &column::<String>(row, "started_at")?)?   stamp(session.started_at())
```
