---
name: migrations
description: Use when writing a Diesel migration, the embedded diesel_migrations migrator or schema.rs regeneration.
---

# Diesel migrations

Owns how a Diesel project writes and applies migrations and keeps `schema.rs` current. The `rust` plugin's
persistence convention owns when migrations run, history immutability, concurrent first use and migration
tests; [persistence](../persistence/SKILL.md) owns queries. Written against Diesel 2.4 and `diesel_migrations` 2.4.

```sh
diesel migration generate create_sessions   # writes migrations/<timestamp>_create_sessions/
diesel migration run                        # against a disposable database; regenerates schema.rs
```

```toml
# diesel.toml
[print_schema]
file = "src/sqlite/schema.rs"
```

Migrations are SQL directories created with `diesel migration generate`, embedded with `embed_migrations!()`
and applied with `MigrationHarness::run_pending_migrations` before serving operations. Each runs in a
transaction unless its `metadata.toml` sets `run_in_transaction = false`; a migration that needs a
connection PRAGMA, such as `foreign_keys = OFF` for a SQLite table rebuild, uses it and writes its own
`BEGIN` and `COMMIT`. Write `down.sql` only when the application actually rolls back. `diesel_migrations`
takes no lock, so a process starting at the same moment as another can fail applying a migration the other
has just applied. If `run_pending_migrations` fails, run it again: success means another process applied
it; otherwise surface the failure.

When another program shares the database and owns its migration history (a second language's runner, a
`user_version` chain), keep that one runner and generate `schema.rs` from the database it migrates. Never
add `__diesel_schema_migrations` beside another history.

Configure `[print_schema]` in `diesel.toml` so `diesel migration run` regenerates `schema.rs`, commit the
file, and check in CI that regenerating it from a freshly migrated database leaves it unchanged. Keep
`diesel_cli` on the same version as `diesel`.

Sources: [Diesel getting started](https://diesel.rs/guides/getting-started),
[diesel_migrations](https://docs.rs/diesel_migrations/latest/diesel_migrations/),
[schema in depth](https://diesel.rs/guides/schema-in-depth).

## Check

For a migration, the embedded migrator or schema regeneration, check its transaction setting, concurrent first use and who owns the migration history.
