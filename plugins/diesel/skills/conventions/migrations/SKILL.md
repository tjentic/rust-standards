---
name: migrations
description: Use when writing a Diesel migration, the embedded diesel_migrations migrator or schema.rs regeneration.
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

Migrations are SQL directories from `diesel migration generate`, embedded with `embed_migrations!()` and applied with `MigrationHarness::run_pending_migrations` before serving operations.

- Each runs in a transaction unless its `metadata.toml` sets `run_in_transaction = false`. A migration that needs a connection PRAGMA (`foreign_keys = OFF` for a SQLite table rebuild) sets that and writes its own `BEGIN` and `COMMIT`.
- Write `down.sql` only when the application rolls back.
- `diesel_migrations` takes no lock, so a concurrent process can fail on a migration the other just applied. If `run_pending_migrations` fails, run it again: success means another process applied it; otherwise surface the failure.
- When another program owns the database's migration history, keep that one runner and generate `schema.rs` from the database it migrates; never add `__diesel_schema_migrations` beside it.
- Configure `[print_schema]` so `diesel migration run` regenerates `schema.rs`, commit it, and check in CI that regenerating from a freshly migrated database changes nothing. Keep `diesel_cli` on `diesel`'s version.

## Check

Check a migration's transaction setting, concurrent first use and who owns the migration history.
