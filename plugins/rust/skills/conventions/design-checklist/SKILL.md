---
name: design-checklist
description: Use when writing or reviewing the design of a Rust change, to check that it decides the crates, modules, domain types, ports, error enums, dependencies and tests before any code.
---

# Rust design checklist

Owns what a design for Rust code must decide.

`design:levels` says which work needs a design, and `design:approach` says what every design contains and how much of this list each level answers. Answer each decision below in the design, not the requirements, or say why it doesn't apply. Each answer follows the convention linked beside it.

## Structure

- **Crates.** Say whether the change stays in one package or needs a workspace. A workspace needs a concrete reason (compile parallelism, isolating a heavy dependency, a second binary, publishing) and splits by subsystem. [Project layout](../project-layout/SKILL.md)
- **Modules.** List each new module with one sentence on what it owns. The model, port traits and use cases of an area go under `domain`; each adapter module is named for what it adapts. Name any `shared` or `common` bucket for its concept instead. [Project layout](../project-layout/SKILL.md)
- **Visibility.** Say which items are exported and which are private or `pub(crate)`. [Project layout](../project-layout/SKILL.md)
- **Wiring.** Say what `main` reads (input, configuration, the clock) and which adapters it builds and passes in. [Project layout](../project-layout/SKILL.md)
- **Names.** Name each new type for what it is and let its module supply the context. A category word such as `Record` or `Manager` needs a reason. [Naming](../naming/SKILL.md)

## Domain types

- **Values.** For each value with an invariant, give the newtype, the invariant, the fallible constructor and its error enum. [Domain design](../domain-design/SKILL.md#values)
- **Entities.** For each entity, give its typed ID (`TypedUuid<Self>` when assigned before the store sees the entity, `Id<T>` when the store assigns it) and the private fields it exposes through getters. [Domain design](../domain-design/SKILL.md#entities)
- **Aggregates.** For each aggregate, name the root, the children it owns by value and the other aggregates it holds by ID. Every change that can break an invariant is a method on the root. [Domain design](../domain-design/SKILL.md#aggregates)
- **State.** For each lifecycle, list the variants with the data each holds and the transitions between them as methods that return a result. [Domain design](../domain-design/SKILL.md#state)
- **Behaviour.** For each operation, name the type that owns it by the receiver cases in domain design: a crate-owned type, then a domain newtype, then an extension trait. Say which operations have no single receiver and stay free functions. [Domain design](../domain-design/SKILL.md#shared-behaviour); [extension traits](../extension-traits/SKILL.md)
- **Events.** List the state changes another module or a published contract reacts to, and who reacts. Say which raise no event. [Domain design](../domain-design/SKILL.md#domain-events)

## Boundaries

- **Ports.** List each port trait with the external boundary it stands for or the several real implementations it has. Say whether any port exists only to be mocked, and which values (such as the current time) are read at the entry point and passed in. [Domain design](../domain-design/SKILL.md#shared-behaviour)
- **Wire and row types.** For each adapter, name the wire or row types it owns and how they convert into domain types at the edge. Say whether any domain type derives serde traits. [Project layout](../project-layout/SKILL.md); [dependency selection](../dependency-selection/SKILL.md)
- **Storage.** If the change stores data, name the selected persistence plugin, the operation that owns each transaction, how storage failures map to not found, conflict and unavailable, the migration that applies, and how an entity is restored. [Persistence](../persistence/SKILL.md); [domain design](../domain-design/SKILL.md#entities)

## Errors

- **Error enums.** List one error enum per fallible operation with its outcomes as variants. Say how a lower error crosses each layer (inside a variant naming what failed, with the cause as the source) and which operations share an enum because their outcomes are identical. [Error handling](../error-handling/SKILL.md)
- **Panics.** List every state treated as impossible and why it cannot occur. Say which failures a correct program can meet and so return a result. [Error handling](../error-handling/SKILL.md)

## Dependencies

- **Crates compared.** For each general-purpose need (parsing, IDs, errors, arguments, dates, serialisation), list the crates surveyed on crates.io with latest release, recent commits and direct dependents, then the one chosen and why; write `no crate found` when none exists. Say whether an unreleased crate is pinned to a full commit. [Dependency selection](../dependency-selection/SKILL.md)

## Tests and toolchain

- **Tests.** List the acceptance cases as things to observe, each with its tier: a unit test in the file it tests, or the integration binary in `tests/it` with a module per area. Say which cases need a real adapter or in-memory fake, and which need the real storage engine. [Testing](../testing/SKILL.md); [persistence](../persistence/SKILL.md)
- **Toolchain.** Say whether the change touches the edition, toolchain pin, `rust-version`, feature flags or the CI gate, and whether it needs `unsafe`, which crates forbid. [Toolchain](../toolchain/SKILL.md)

An example design records its answers like this (names and comparison made up).

```text
Modules:   domain::card (Card, Title, Status, CardEvent; ports.rs: CardStore; service.rs), sqlite, cli.
Types:     Title newtype (non-empty, at most 80 characters, TitleError); Card entity, TypedUuid<Card>; Status enum, Card::finish -> Result<(), FinishError>.
Ports:     CardStore, because the sqlite adapter is an external boundary; the clock is read in main and passed in.
Errors:    FinishError { AlreadyDone, Storage(#[source]) }; TitleError { Empty, TooLong }.
Crates:    thiserror (kept: maintained, most dependents); clap vs argh: clap, more dependents and subcommands needed.
Tests:     finishing a done card is refused (unit); a card survives a restart (integration, real SQLite).
```

## Check

Check that each decision is answered or marked not applicable, and that each answer follows its linked convention.
