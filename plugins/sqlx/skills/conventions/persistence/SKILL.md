---
name: persistence
description: Use when writing an SQLx pool, query, row type, transaction, sqlx::Error or SQLite connection.
---

# SQLx persistence

Owns SQLx pools, query construction, row mapping, transactions, `sqlx::Error` classification and SQLite connection setup.

The `rust` plugin's persistence convention owns transaction scope, failure categories and SQLite engine rules, and its project layout convention owns adapter row types. [Migrations](../migrations/SKILL.md) owns the schema. Written against SQLx 0.9.

```rust
#[derive(sqlx::FromRow)]
struct Record {
    id: i64,
    name: String,
}

async fn rename(pool: &SqlitePool, id: i64, name: &str) -> Result<Option<Record>, sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let record = sqlx::query_as::<_, Record>("UPDATE records SET name = ? WHERE id = ? RETURNING id, name")
        .bind(name)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(record)
}
```

## Pools and queries

- Create one pool for the application's lifetime and pass `&SqlitePool`, or `&mut *tx` inside a transaction, to the operation; cloning a pool shares it.
- Bind every value with `.bind`. SQLx 0.9 accepts only a `&'static str` as query text: build dynamic SQL with `QueryBuilder` and `push_bind`, and wrap a string in `AssertSqlSafe` only when every part is trusted (such as an identifier from a fixed set), saying why beside it.
- Choose runtime queries or the `query!` macros per project; [migrations](../migrations/SKILL.md) covers the macros' metadata.

## Rows

Map rows into adapter row structs with `#[derive(sqlx::FromRow)]` and `query_as`, and convert them into domain types with `TryFrom`. Use `fetch_optional` where absence is normal; `fetch_one` yields `sqlx::Error::RowNotFound`.

## Transactions and failures

- Begin with `pool.begin()`, run every participating statement on `&mut *tx` and `commit()`; a dropped `Transaction` rolls back.
- On SQLite, begin a transaction that reads before it writes with `pool.begin_with("BEGIN IMMEDIATE")`; a deferred one upgrading to a write can fail with `SQLITE_BUSY` without waiting for the busy timeout.
- Classify `sqlx::Error` at the adapter: `RowNotFound` is not found; `Error::Database(error)` with `error.is_unique_violation()` or `error.is_foreign_key_violation()` is a conflict; anything else is unavailable storage, kept as the source.

## SQLite connection

- Build `SqliteConnectOptions` with `filename`, `create_if_missing(true)`, `busy_timeout` and `journal_mode`, so every pooled connection gets them. SQLx enables `foreign_keys` by default; leave it on for the pool.
- Size the pool with `SqlitePoolOptions::max_connections` deliberately (`1` for one writer; the default is 10).
- Declare `sqlx` with `default-features = false` and the features used: `runtime-tokio`, `sqlite-bundled` (or `sqlite-unbundled` for the system library), `migrate`, `derive` for `FromRow`, `macros` for the query macros, and each type feature. Choose the specific `sqlite-*` features over the umbrella `sqlite`, which also enables extension loading and deserialization.

## Check

Check how values are bound, how rows map into domain types and how failures are classified. Verify a storage change against a real temporary database.
