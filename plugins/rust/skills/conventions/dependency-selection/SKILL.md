---
name: dependency-selection
description: Use before writing general-purpose Rust code, when deciding whether to take a crate and which one, and when using what a dependency already provides.
---

# Rust dependency selection

Owns when to take a dependency and how to use what a dependency already provides.

Each project chooses its crates, as `dev:adopting-conventions` keeps them, except where a convention adopts one for every project (`easy-ext` in [extension traits](../extension-traits/SKILL.md), `newtype-uuid` in [domain design](../domain-design/SKILL.md#entities)).

## Taking a dependency

- Search crates.io before writing general-purpose code: a type, trait, macro, wrapper, parser, encoder, conversion or algorithm another project would need unchanged (typed IDs: `newtype-uuid`; lenient parsing: `serde_with`; errors: `thiserror`; extension traits: `easy-ext`; arguments: `clap`; dates: `chrono`). Write it yourself only when no crate does the job the way the project needs, and say so in the change.
- Survey the candidates and name those compared in the change description. Choose an actively maintained crate (recent release and commits), and among those the most direct dependents (`reverse_dependencies`, not downloads).
- Where a convention shows hand-written code that a maintained crate provides, use the crate and propose correcting the convention.
- In review, hand-written general-purpose code that a maintained crate provides is a finding; name the crate.
- Consume an external implementation as a managed Cargo dependency: a published release, or for unreleased code a Git source pinned to a full commit (`rev = "<40-character hash>"`). Fork when upstream changes are needed; copying, nesting, vendoring or a submodule needs a concrete reason. Checked by RS106.
- Keep external types and errors behind a narrow adapter boundary exposing only what callers need. [Project layout](../project-layout/SKILL.md) owns wire and row types; [error handling](../error-handling/SKILL.md) owns error mapping.

## Using what a dependency provides

- Before writing a parser, encoder or conversion, use the library's own trait (serde's `Deserialize` and `Serialize`, rusqlite's `FromSql` and `ToSql`, `FromStr`), enabling the crate's feature for the foreign type. Write your own only when the library's behaviour conflicts with a contract, and record that contract beside the code.
- Parse external data into typed wire structs (`#[derive(Deserialize)]`) at the adapter edge, never navigating it as `serde_json::Value`.

```rust
/// Timestamps as the workflow database stores them: RFC 3339 UTC text ending in `Z`.
/// Queries order these columns as text, so every writer uses this one format.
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

Before writing general-purpose code, search crates.io and survey candidates; use what a dependency provides; in review flag hand-written code a maintained crate provides.
