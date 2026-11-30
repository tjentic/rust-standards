---
name: persistence
description: Use when writing a SeaORM entity, ActiveModel write, upsert, transaction, DbErr or connection.
---

# SeaORM persistence

Owns SeaORM entities, ActiveModel writes, transactions, `DbErr` classification and connection setup. The
`rust` plugin's persistence convention owns transaction scope, failure categories and SQLite engine rules,
and its project layout convention owns adapter row types. [Migrations](../migrations/SKILL.md) owns the schema.
Written against SeaORM 2.0.

```rust
let txn = db.begin().await?;
let row = session::Entity::insert(session::ActiveModel {
    id: NotSet,
    host: Set(handle.host().as_str().to_owned()),
    native_id: Set(handle.native_id().to_string()),
    cwd: Set(cwd.to_owned()),
    ended_at: Set(None),
})
.on_conflict(
    OnConflict::columns([session::Column::Host, session::Column::NativeId])
        .update_columns([session::Column::Cwd, session::Column::EndedAt])
        .to_owned(),
)
.exec_with_returning(&txn)
.await?;
txn.commit().await?;
```

## Entities are adapter row types

Entities (`DeriveEntityModel`) live in the storage adapter as `pub(crate)` row types and convert to and from
domain types with `TryFrom` and `From` at the edge. The domain never holds a `Model` or `ActiveModel`, and
no domain type derives a SeaORM trait. Write each entity to match the migrated schema, with `Option<T>`
exactly where the column is nullable. Declare relations with SeaORM 2's `#[sea_orm::model]` fields
(`HasOne`, `HasMany`) only for joins the adapter uses. Check hand-written entities against
`sea-orm-cli generate entity` run on a migrated disposable database.

## Writes

Build an `ActiveModel` with `Set` for every written column and `NotSet` only for a generated one, such as an
auto-increment key. List in `update_columns` only columns the ActiveModel sets: a `NotSet` column's
`excluded` value is its default, so updating it overwrites the stored value. Use `exec_with_returning` to
get the stored row from the same statement. Upsert by a natural unique key with
`on_conflict(OnConflict::columns(..))` rather than reading and then inserting, which races. To insert or
get an existing row's ID, use a no-op `DO UPDATE` (`update_column` of a key column) with
`exec_with_returning`. When skipping an existing row is a normal outcome, use
`on_conflict_do_nothing_on([columns])`; its `TryInsert::exec` returns `TryInsertResult::Conflicted`. Plain
`on_conflict_do_nothing` targets only the primary key. RETURNING on SQLite needs the
`sqlite-use-returning-for-3_35` feature.

## Transactions and failures

Begin with `TransactionTrait::begin`, pass `&txn` to every participating call and `commit()` it; a dropped
`DatabaseTransaction` rolls back. On SQLite, begin a transaction that reads before it writes with
`begin_with_options(TransactionOptions { sqlite_transaction_mode: Some(SqliteTransactionMode::Immediate),
..Default::default() })`. A deferred transaction that later upgrades to a write can fail with
`SQLITE_BUSY` without waiting for the busy timeout. Write a helper generic over `impl ConnectionTrait` so
it runs on a connection or a transaction.

Classify `DbErr` into the operation's error at the adapter. `RecordNotFound` and `RecordNotUpdated` are not
found. `sql_err()` returning `SqlErr::UniqueConstraintViolation` or `SqlErr::ForeignKeyConstraintViolation`
is a conflict. Anything else is unavailable storage, kept as the source.

## SQLite connection

Build `SqliteConnectOptions` from the path with `create_if_missing(true)`, `busy_timeout` and
`journal_mode`. SQLx enables `foreign_keys` by default; never turn it off for the pool. Connect a pool with
`SqlitePoolOptions`, sized deliberately (`max_connections(1)` for one writer; SQLx defaults to 10), and wrap
it with `SqlxSqliteConnector::from_sqlx_sqlite_pool`. Take these types from `sea_orm::sqlx`, the SQLx that
SeaORM was built with, rather than adding a separate `sqlx` dependency. A URL connection through
`ConnectOptions::map_sqlx_sqlite_opts` takes the same options; SeaORM then defaults the pool to one
connection and checks the SQLite version for RETURNING.

Declare `sea-orm` with `default-features = false` and the features used: `sqlx-sqlite`, `runtime-tokio`,
`macros`, `sqlite-use-returning-for-3_35` and each `with-*` type. Declare `sea-orm-migration` with
`default-features = false`, `sqlx-sqlite` and `runtime-tokio`, which drops its `cli` default; it still
enables `sea-orm`'s default features in the build.

## Synchronous programs

`sea-orm-sync`, published by the SeaORM maintainers since 2.0, is SeaORM over rusqlite without async.
Prefer it to running async SeaORM inside a runtime in a synchronous program. It has no migration crate,
because `sea-orm-migration` is async. In November 2026 it had no published dependents, so check its
release cadence when choosing it.

Sources: [SeaORM docs](https://www.sea-ql.org/SeaORM/docs/index/),
[SeaORM 2.0](https://www.sea-ql.org/blog/2025-10-20-sea-orm-2.0/),
[insert and upsert](https://www.sea-ql.org/SeaORM/docs/basic-crud/insert/),
[DbErr](https://docs.rs/sea-orm/latest/sea_orm/error/enum.DbErr.html),
[ConnectOptions](https://docs.rs/sea-orm/latest/sea_orm/struct.ConnectOptions.html),
[SQLite transactions](https://www.sqlite.org/lang_transaction.html).

## Check

For an entity, a write or upsert, a transaction, a `DbErr` or a connection, check how the adapter maps rows, which columns a write sets and how the failure is classified. Verify a storage change against a real temporary database, as the `rust` plugin's persistence convention requires.
