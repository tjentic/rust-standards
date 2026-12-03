---
name: migrations
description: Use when writing an SQLx migration file, the embedded migrator or the query macros' .sqlx offline metadata.
---

# SQLx migrations

Owns SQLx migration files, how they are applied and the query macros' offline metadata.

The `rust` plugin's persistence convention owns when migrations run, history immutability, concurrent first use and migration tests; [persistence](../persistence/SKILL.md) owns queries. Written against SQLx 0.9.

```sh
sqlx migrate add create_sessions   # writes migrations/<timestamp>_create_sessions.sql
sqlx migrate build-script          # writes build.rs, so a new migration rebuilds the binary
# Only when the query macros are used, against a migrated disposable database:
cargo sqlx prepare --workspace -- --all-targets --all-features
cargo sqlx prepare --check --workspace -- --all-targets --all-features
```

- Migrations are SQL files under `migrations/`, created with `sqlx migrate add` and embedded with `sqlx::migrate!()`. Commit the `build.rs` from `sqlx migrate build-script` so a new migration rebuilds the binary, and check a new migration ships in a fresh build. Keep `sqlx-cli` on `sqlx`'s version.
- Run the embedded `Migrator` before serving operations. Each migration runs in its own transaction unless its file starts with `-- no-transaction`; a migration that needs a connection PRAGMA (`foreign_keys = OFF` for a SQLite table rebuild) sets it and writes its own `BEGIN` and `COMMIT`.
- SQLx takes no migration lock on SQLite, so a concurrent process can fail on a migration the other just applied. If `run` fails, run it again: success means another process applied it; otherwise surface the failure.
- The query macros check SQL against a live database or the committed `.sqlx` metadata; runtime `query` and `query_as` get no compile-time check. When the macros are used, generate the metadata from the migrated disposable schema across every feature and target combination, commit `.sqlx/` and check it in CI with `cargo sqlx prepare --check`. Set `SQLX_OFFLINE=true` for offline builds. Neither replaces real-engine migration and transaction tests.

## Check

Check a migration's transaction directive, rebuild tracking, concurrent first use and offline build.
