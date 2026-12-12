---
name: migrations
description: Use when writing, changing or reviewing an SQLx migration file, the embedded sqlx::migrate! migrator, or the query macros' .sqlx offline metadata.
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

- Write migrations as SQL files under `migrations/` with `sqlx migrate add`, embedded with `sqlx::migrate!()`. Commit the `build.rs` from `sqlx migrate build-script`, and check a new migration ships in a fresh build. Keep `sqlx-cli` on `sqlx`'s version.
- Run the embedded `Migrator` before serving operations. Each migration runs in its own transaction unless its file starts with `-- no-transaction`; start a migration needing a connection PRAGMA (`foreign_keys = OFF` for a SQLite table rebuild) that way and write its own `BEGIN` and `COMMIT`.
- SQLx takes no migration lock on SQLite, so when `run` fails, run it again: success means another process applied it; otherwise surface the failure.
- When the query macros are used, generate their metadata from the migrated disposable schema across every feature and target combination, commit `.sqlx/`, check it in CI with `cargo sqlx prepare --check` and set `SQLX_OFFLINE=true` for offline builds. Still test migrations and transactions against the real engine.

## Check

Check a migration's transaction directive, rebuild tracking, concurrent first use and offline build.
