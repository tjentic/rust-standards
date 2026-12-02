---
name: dependency-selection
description: Use before writing general-purpose Rust code, when deciding whether to take a crate and which one, and when using what a dependency already provides.
---

# Rust dependency selection

Owns when to take a dependency and how to use what a dependency already provides. It is not a catalogue: each
project chooses its crates, as the `dev:adopting-conventions` task keeps them,
except where a convention adopts one for every project (`easy-ext` in [extension traits](../extension-traits/SKILL.md),
`newtype-uuid` in [domain design](../domain-design/SKILL.md#entities)).

## Agreed

### Taking a dependency

- Search crates.io before writing any general-purpose code: a type, trait, macro, wrapper, parser, encoder,
  conversion or algorithm that another project would need unchanged. Typed IDs (`newtype-uuid`), lenient
  field parsing (`serde_with`), error types (`thiserror`), extension traits (`easy-ext`), command-line
  arguments (`clap`) and date arithmetic (`chrono`) all have maintained crates. Write it yourself only when
  the survey finds no crate that does the job the way the project needs, and say so in the change. A
  dependency is not a cost to minimise; reinvented code is. Why: the crate is tested by everyone who uses it,
  and the project keeps only its own logic. Source: Tommy, 2026-11-29, after hand-written typed UUIDs and
  lenient parsing duplicated `newtype-uuid` and `serde_with`.
- Survey the candidates on crates.io before choosing; never take the first crate found. Choose the one that is
  actively maintained, with a recent release and recent commits, and among those the one with the most direct
  dependents (`reverse_dependencies`, not downloads, which transitive pulls inflate). Why: the first crate found
  for extension traits, `extend`, had had no release since 2023, while `easy-ext` was maintained and more
  widely depended on among maintained options. Name the candidates compared in the change description.
  Source: Tommy, 2026-11-29.
- Code a convention shows by hand does not override this rule. When a maintained crate provides it, use the
  crate and propose correcting the convention. Why: the entity-ID convention's hand-written `Id<T>` was
  extended to UUIDs instead of using `newtype-uuid`. Source: Tommy, 2026-11-29.
- In review, hand-written general-purpose code that a maintained crate provides is a finding; name the crate.
  Source: Tommy, 2026-11-29.
- Consume an external implementation as a managed Cargo dependency. Prefer a published release; when unreleased
  code is needed, pin the Git source to a full commit (`rev = "<40-character hash>"`). Fork when upstream changes
  are necessary; copying or nesting a repository, vendoring its source or using a submodule needs a concrete
  reason beyond consuming the crate. Why: upstream code stays separately maintained and resolution stays
  reproducible. Source: Python dependency selection (Tommy, 2026-10-26); the Cargo book, "Specifying
  dependencies". `check-rust-standards` checks Git pins (RS106).
- Keep external types and errors behind a narrow adapter boundary that exposes only what its callers need.
  [Project layout](../project-layout/SKILL.md) owns wire and row types and [error handling](../error-handling/SKILL.md) owns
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
[`DateTimeExt`](../extension-traits/SKILL.md) and records the contract beside it:

```rust
/// Timestamps as the workflow database stores them: RFC 3339 UTC text ending in `Z`, which Python
/// reads too. Queries order these columns as text, so every writer uses this one format.
/// rusqlite's `chrono` feature is not used: its `ToSql` writes `YYYY-MM-DD HH:MM:SS.f+00:00`.
#[ext(DateTimeExt)]
impl DateTime<Utc> {
    fn stamp(&self) -> String { … }
}

#[derive(Deserialize)]
struct Pull { number: u64, head: Head }
#[derive(Deserialize)]
struct Head { sha: String }               // pull.head.sha, not value["head"]["sha"].as_str()
```

## Check

Before writing general-purpose code (a type, trait, macro, wrapper, parser, encoder or conversion another project would need unchanged), search crates.io and survey the candidates. Use what a dependency already provides, and in review flag hand-written code that a maintained crate provides.
