# Rust dependency selection

Owns when to take a dependency and how to use what a dependency already provides. It is not a catalogue: each
project chooses its crates, as the [adoption instruction](../instruction/adopting-conventions.md) keeps them.

## Agreed

### Taking a dependency

- The standard library comes first; a dependency must add something it can't do adequately. Why: every
  dependency is code to update, audit and lock. Source: Python dependency selection (Tommy, 2026-10-26).
- Assess a crate's maintenance before adopting it. Why: an abandoned crate becomes the project's to maintain.
  Source: Python dependency selection (Tommy, 2026-10-26).
- Consume an external implementation as a managed Cargo dependency. Prefer a published release; when unreleased
  code is needed, pin the Git source to a full commit (`rev = "<40-character hash>"`). Fork when upstream changes
  are necessary; copying or nesting a repository, vendoring its source or using a submodule needs a concrete
  reason beyond consuming the crate. Why: upstream code stays separately maintained and resolution stays
  reproducible. Source: Python dependency selection (Tommy, 2026-10-26); the Cargo book, "Specifying
  dependencies".
- Keep external types and errors behind a narrow adapter boundary that exposes only what its callers need.
  [Project layout](project-layout.md) owns wire and row types and [error handling](error-handling.md) owns
  error mapping. Why: the crate can be replaced or upgraded without its contracts spreading through the domain.
  Source: Python dependency selection (Tommy, 2026-10-26).

### Using what a dependency provides

- Before writing a parser, encoder or conversion, use the trait the library already defines (serde's
  `Deserialize` and `Serialize`, rusqlite's `FromSql` and `ToSql`, `FromStr`), enabling the crate's feature
  for the foreign type when needed. Write your own only when the library's behaviour conflicts with a
  contract, and record which contract beside the code. Why: the library's implementation is maintained and
  tested with it. Source: Tommy, 2026-11-29.
- Parse external data into typed wire structs (`#[derive(Deserialize)]`) at the adapter edge; never navigate it
  as `serde_json::Value`. Why: the struct records the expected shape, and a missing or mistyped field fails at
  the edge with serde's error. Source: Tommy, 2026-11-29.

The TJentic workflow database stores RFC 3339 `…T…Z` text and sorts timestamps as text
(`ORDER BY started_at`). rusqlite's `chrono` feature writes `2026-11-08 12:00:00+00:00` (`%F %T%.f%:z`), so
mixing the two would misorder rows. The listener therefore keeps chrono's own RFC 3339 formatter behind
[`DateTimeExt`](extension-traits.md) and records the contract beside it:

```rust
/// Timestamps as the workflow database stores them: RFC 3339 UTC text (`…T…Z`), which Python reads
/// and SQL sorts as text. Mixing in rusqlite's `chrono` format would misorder rows.
trait DateTimeExt {
    fn stamp(&self) -> String;
}

#[derive(Deserialize)]
struct Pull { number: u64, head: Head }
#[derive(Deserialize)]
struct Head { sha: String }               // pull.head.sha, not value["head"]["sha"].as_str()
```
