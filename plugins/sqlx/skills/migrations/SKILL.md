---
name: migrations
description: Use when writing an SQLx migration file, the embedded migrator or the query macros' .sqlx offline metadata.
---

# SQLx migrations

Owns SQLx migration files, how they are applied and the query macros' offline metadata. The `rust` plugin's
persistence convention owns when migrations run, history immutability, concurrent first use and migration
tests; [persistence](../persistence/SKILL.md) owns queries. Written against SQLx 0.9.

```sh
sqlx migrate add create_sessions   # writes migrations/<timestamp>_create_sessions.sql
sqlx migrate build-script          # writes build.rs, so a new migration rebuilds the binary
# Only when the query macros are used, against a migrated disposable database:
cargo sqlx prepare --workspace -- --all-targets --all-features
cargo sqlx prepare --check --workspace -- --all-targets --all-features
```

Migrations are SQL files under `migrations/`, created with `sqlx migrate add` and embedded with
`sqlx::migrate!()`. Commit the `build.rs` that `sqlx migrate build-script` writes, so adding a migration
rebuilds the binary that embeds it, and check that a new migration ships in a fresh build. Keep `sqlx-cli`
on the same version as `sqlx`.

Run the embedded `Migrator` before serving operations. Each migration runs in its own transaction unless
its file starts with `-- no-transaction`; a migration that needs a connection PRAGMA, such as
`foreign_keys = OFF` for a SQLite table rebuild, uses it and writes its own `BEGIN` and `COMMIT`. SQLx takes
no migration lock on SQLite, so a process starting at the same moment as another can fail applying a
migration the other has just applied. If `run` fails, run it again: success means another process applied
it; otherwise surface the failure.

The query macros check SQL against a live database or the committed `.sqlx` metadata; runtime `query` and
`query_as` calls get no compile-time checking from it. When the macros are used, generate the metadata from
the migrated disposable schema across every feature and target combination, commit `.sqlx/` and check it in
CI with `cargo sqlx prepare --check`. Set `SQLX_OFFLINE=true` for offline builds so an ambient
`DATABASE_URL` cannot change the build. Neither replaces real-engine migration and transaction tests.

Sources: [SQLx CLI](https://github.com/launchbadge/sqlx/blob/main/sqlx-cli/README.md),
[migrate!](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html),
[Migrator](https://docs.rs/sqlx/latest/sqlx/migrate/struct.Migrator.html).

## Check

For a migration, the embedded migrator or `.sqlx` metadata, check its transaction directive, rebuild tracking, concurrent first use and offline build.
