---
name: conventions
description: Use the project's selected SQLx conventions when writing SQLx pools, queries, row mapping, transactions, sqlx::Error handling, SQLite connections, migrations or query-macro metadata.
---

# Apply the SQLx standards

Read the applicable conventions under `standards/convention/` in this package, together with the `rust` plugin's.

- For a pool, a query, a row type, a transaction, a `sqlx::Error` or a connection, check how values are bound, how rows map into domain types and how the failure is classified. [Persistence](../../standards/convention/persistence.md)
- For a migration, the embedded migrator or `.sqlx` metadata, check its transaction directive, rebuild tracking, concurrent first use and offline build. [Migrations](../../standards/convention/migrations.md)

Verify a storage change against a real temporary database, as the `rust` plugin's persistence convention requires.
