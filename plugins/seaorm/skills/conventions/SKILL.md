---
name: conventions
description: Use the project's selected SeaORM conventions when writing SeaORM entities, ActiveModel writes, upserts, transactions, DbErr handling, connections or sea-orm-migration migrations.
---

# Apply the SeaORM standards

Read the applicable conventions under `standards/convention/` in this package, together with the `rust` plugin's.

- For an entity, a write or upsert, a transaction, a `DbErr` or a connection, check how the adapter maps rows, which columns a write sets and how the failure is classified. [Persistence](../../standards/convention/persistence.md)
- For a migration, or code that applies migrations at startup, check its transaction setting, its independence from entities and concurrent first use. [Migrations](../../standards/convention/migrations.md)

Verify a storage change against a real temporary database, as the `rust` plugin's persistence convention requires.
