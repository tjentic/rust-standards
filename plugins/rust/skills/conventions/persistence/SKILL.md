---
name: persistence
description: Use when changing Rust storage code, whatever the library, for transactions, failure classification, schema lifecycle and real-engine tests.
---

# Persistence

Owns library-independent storage rules: transactions, failure classification, schema lifecycle and tests.

Library-independent storage rules. Each project chooses its persistence library; the `diesel`, `seaorm` and `sqlx` plugins in the tjentic marketplace hold those libraries' rules. [Project layout](../project-layout/SKILL.md) owns adapter and row types; [error handling](../error-handling/SKILL.md) owns errors.

```rust
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("work item {0} is already linked")]
    Conflict(WorkItemRef),
    #[error("link store unavailable")]
    Unavailable(#[source] Box<dyn std::error::Error + Send + Sync>),
}
// The adapter classifies its library's error; the domain never sees a driver type.
```

## Transactions

The operation that needs atomicity owns the transaction: begin it once, send every participating statement through it and commit only when the operation succeeds. A statement sent through the pool or connection is outside it. Dropping an unfinished transaction rolls it back; handle a commit failure explicitly. Keep network calls and user interaction outside an open transaction.

## Failures

Map library failures at the adapter boundary into the operation's own error, keeping not found, constraint conflict and unavailable storage distinct; never turn any of them into a successful empty result.

## Schema lifecycle

- Apply pending migrations before admitting any operation that needs them, and make a migration failure a visible startup or deployment failure.
- Add a new migration rather than rewriting one deployed data depends on.
- Run each migration in a transaction where the engine supports transactional DDL, so a failure leaves the previous schema.
- Concurrent first use by several processes must serialise or tolerate another process having applied the same migration.

## Tests

Exercise constraints, transaction rollback and migrations against a real temporary instance of the selected engine. Test an empty database and an upgrade from a representative prior schema, checking that data survives and constraints hold, and that a failing migration leaves the previous schema and the migration unrecorded. [Testing](../testing/SKILL.md)

## SQLite

- Enable foreign-key enforcement on every pooled connection (it is per connection), and set the busy timeout and journal mode deliberately.
- WAL allows concurrent readers but one writer. Back up with the engine's backup API, not by copying the main file, and verify a restore.
- Set PRAGMAs that change connection behaviour in connection options, since they may not take effect inside a migration transaction.
- PostgreSQL and MySQL do not inherit these rules.

## Check

Check transaction ownership, schema lifecycle and real-engine verification.
