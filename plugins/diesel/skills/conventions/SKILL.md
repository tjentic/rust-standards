---
name: conventions
description: Use the project's selected Diesel conventions when writing Diesel schema modules, row types, queries, upserts, transactions, diesel::result::Error handling, SQLite connections or diesel_migrations migrations.
---

# Apply the Diesel standards

Read the applicable conventions under `standards/convention/` in this package, together with the `rust` plugin's.

- For `schema.rs`, a row type, a query or upsert, a transaction, a `diesel::result::Error` or a connection, check how rows map into domain types, how values are bound and how the failure is classified. [Persistence](../../standards/convention/persistence.md)
- For a migration, the embedded migrator or schema regeneration, check its transaction setting, concurrent first use and who owns the migration history. [Migrations](../../standards/convention/migrations.md)

Verify a storage change against a real temporary database, as the `rust` plugin's persistence convention requires.
