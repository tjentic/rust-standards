---
name: migrations
description: Use when writing, changing or reviewing a Diesel migration, its up.sql, down.sql or metadata.toml, the embedded diesel_migrations migrator, or regenerating schema.rs.
---

# Diesel migrations

Owns Diesel migrations and `schema.rs` regeneration. The `rust` plugin's persistence convention owns when migrations run, history immutability, concurrent first use and migration tests; [persistence](../persistence/SKILL.md) owns queries. Written against Diesel 2.4.

```sh
diesel migration generate create_sessions   # writes migrations/<timestamp>_create_sessions/
diesel migration run                        # against a disposable database; regenerates schema.rs
```

```toml
# diesel.toml
[print_schema]
file = "src/sqlite/schema.rs"
```

Write migrations as SQL directories from `diesel migration generate`, embed them with `embed_migrations!()` and apply them with `MigrationHarness::run_pending_migrations` before serving operations.

- Each runs in a transaction unless its `metadata.toml` sets `run_in_transaction = false`. Set that in a migration needing a connection PRAGMA (`foreign_keys = OFF` for a SQLite table rebuild), and write its own `BEGIN` and `COMMIT`.
- Write `down.sql` only when the application rolls back.
- `diesel_migrations` takes no lock, so when `run_pending_migrations` fails, run it again: success means another process applied it; otherwise surface the failure.
- When another program owns the database's migration history, keep that one runner and generate `schema.rs` from the database it migrates, without a `__diesel_schema_migrations` table beside it.
- Configure `[print_schema]` so `diesel migration run` regenerates `schema.rs`, commit it, and check in CI that regenerating from a freshly migrated database changes nothing. Keep `diesel_cli` on `diesel`'s version.

## Check

Check a migration's transaction setting, concurrent first use and who owns the migration history.
