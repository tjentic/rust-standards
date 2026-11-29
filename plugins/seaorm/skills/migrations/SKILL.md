---
name: migrations
description: Use when writing a sea-orm-migration migration, or code that applies migrations at startup.
---

# SeaORM migrations

Owns how a SeaORM project writes and applies migrations. The `rust` plugin's persistence convention owns
when they run, history immutability, concurrent first use and migration tests;
[persistence](../persistence/SKILL.md) owns entities.

```rust
#[derive(DeriveMigrationName)]
pub(crate) struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    fn use_transaction(&self) -> Option<bool> {
        Some(true)
    }

    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Sessions::Table)
                    .col(pk_auto(Sessions::Id))
                    .col(string(Sessions::Host))
                    .col(string(Sessions::NativeId))
                    .col(string(Sessions::Cwd))
                    .col(timestamp_with_time_zone_null(Sessions::EndedAt))
                    .index(Index::create().unique().col(Sessions::Host).col(Sessions::NativeId))
                    .to_owned(),
            )
            .await
    }
}
```

Migrations are the only author of the schema. Each is a module named `mYYYYMMDD_HHMMSS_<what>`, listed in
order by one `Migrator: MigratorTrait`. An application keeps them in a `migration` module of its storage
adapter unless a separate migration crate or CLI is a concrete need. Name tables and columns with
`DeriveIden` enums local to the migration and build columns with the `sea_orm_migration::schema` helpers.
Never reference entities, which change after the migration ships, and never apply SeaORM 2's entity-first
schema sync (`schema-sync`, `SchemaBuilder::sync`) to a schema with deployed data.

`sea-orm-migration` wraps a migration in a transaction only on PostgreSQL by default. Return `Some(true)`
from `use_transaction` so a failed SQLite migration rolls back together with its `seaql_migrations` record.
A migration that needs a connection PRAGMA, such as `foreign_keys = OFF` for a SQLite table rebuild,
returns `Some(false)` and manages its own transaction with `manager.begin()` and `commit()`. Implement
`down` only when the application actually rolls back.

At startup, call `Migrator::up(db, None)` when `Migrator::get_pending_migrations(db)` is non-empty, before
serving operations. If `up` fails, check the pending migrations again: an empty list means another process
applied them; otherwise surface the failure.

Sources: [setting up migrations](https://www.sea-ql.org/SeaORM/docs/migration/setting-up-migration/),
[running migrations](https://www.sea-ql.org/SeaORM/docs/migration/running-migration/),
[MigrationTrait](https://docs.rs/sea-orm-migration/latest/sea_orm_migration/trait.MigrationTrait.html).

## Check

For a migration, or code that applies migrations at startup, check its transaction setting, its independence from entities and concurrent first use.
