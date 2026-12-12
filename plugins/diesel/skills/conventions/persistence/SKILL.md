---
name: persistence
description: "Use when writing, changing or reviewing Diesel code: a table! schema module, row struct, query, upsert, transaction, diesel::result::Error or SQLite connection."
---

# Diesel persistence

Owns Diesel's schema module, row types, queries, transactions, `diesel::result::Error` classification and SQLite connection setup. The `rust` plugin's persistence convention owns transaction scope, failure categories and SQLite engine rules, and its project layout convention adapter row types; [migrations](../migrations/SKILL.md) owns the schema's history. Written against Diesel 2.4.

```rust
#[derive(Queryable, Selectable)]
#[diesel(table_name = schema::sessions, check_for_backend(Sqlite))]
pub(crate) struct Session { id: i64, host: String, native_id: String, cwd: String }

fn open(conn: &mut SqliteConnection, row: &NewSession) -> QueryResult<Session> {
    conn.immediate_transaction(|conn| {
        diesel::insert_into(sessions::table)
            .values(row)
            .on_conflict((sessions::host, sessions::native_id))
            .do_update()
            .set(sessions::cwd.eq(&row.cwd))
            .returning(Session::as_returning())
            .get_result(conn)
    })
}
```

## Schema and row types

- Generate `schema.rs` with `diesel print-schema` from the migrated database, as [migrations](../migrations/SKILL.md) keeps it, rather than editing it.
- Make row types `pub(crate)` structs in the storage adapter: `#[derive(Queryable, Selectable)]` with `#[diesel(check_for_backend(Sqlite))]` for reads, `Insertable` or `AsChangeset` for writes.
- Convert them to and from domain types with `TryFrom` and `From` at the edge; domain types derive no Diesel trait.
- Select with `Row::as_select()` and return with `Row::as_returning()`, so columns come from fields, not order.

## Queries

- Use the query DSL, which binds every value; send raw SQL through `sql_query` with every value bound by `.bind::<SqlType, _>(value)`, never built with `format!` (RS013 checks the inline form). For SQL whose variable part cannot be bound, such as a PRAGMA mode or a table name, choose the whole statement with a `match` over a fixed set of string constants, never from input.
- Use `.optional()` where absence is normal; `get_result` and `first` otherwise return `Error::NotFound`.
- Upsert by a natural unique key with `insert_into(..).values(..).on_conflict(columns)` and `do_update().set(..)` or `do_nothing()`.

## Transactions and failures

- `conn.transaction(|conn| ..)` commits on `Ok` and rolls back on `Err`; a nested call is a savepoint. Return the operation's own error from the closure, converted from `diesel::result::Error`.
- On SQLite, use `immediate_transaction` for a transaction that reads before it writes: a deferred one upgrading to a write can fail with `SQLITE_BUSY` without waiting for the busy timeout.
- Classify `diesel::result::Error` at the adapter: `NotFound` is not found; `DatabaseError(DatabaseErrorKind::UniqueViolation | DatabaseErrorKind::ForeignKeyViolation, _)` is a conflict; anything else is unavailable storage, kept as the source.

## SQLite connection

- Open with `SqliteConnection::establish(path)`, then on every connection call `set_foreign_keys_enabled(true)` and `set_busy_timeout`, and set `PRAGMA journal_mode` through `sql_query`. A pool (the `r2d2` feature) applies the same in its `CustomizeConnection`.
- On a connection that may open an untrusted file, also call `set_defensive(true)` and `set_trusted_schema(false)`.
- Copy a live database with `VACUUM INTO` through `sql_query`.
- Declare `diesel` with the `sqlite` feature, `returning_clauses_for_sqlite_3_35` (for RETURNING) and each type feature (`chrono`, `uuid`). To compile SQLite in, add `libsqlite3-sys` with `bundled` at a version within Diesel's supported range.

## Check

Check row mapping, value binding, statement construction and failure classification, verified against a real temporary database. A statement with an unbindable part comes from a `match` over string constants, never from input.
