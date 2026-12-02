---
name: design-checklist
description: Use when writing or reviewing the design of a Rust change, to check that it decides the crates, modules, domain types, ports, error enums, dependencies and tests before any code.
---

# Rust design checklist

Owns what a design for Rust code must decide. `design:levels` says which work needs a design, and `design:approach` says what every design contains and how much of this list a design at each level answers. Answer each decision below in the design, never in the requirements, or say why it doesn't apply. Each answer follows the Rust convention linked beside it.

Why: these decisions are costly to change once code exists. A design that leaves them open is reviewed against them later, at higher cost. Source: [TJentic plan, design before code](https://github.com/tjentic/tjentic/blob/c2f9be2068cc75fd391bb37cea39e891c21beec3/plans/migration/PLAN.md#design-before-code-in-every-project) (Tommy, 2026-11-30).

## Agreed

### Structure

- **Crates.** State whether the change stays in one package or needs a workspace. A workspace needs a concrete reason (compile parallelism, isolating a heavy dependency, a second binary, publishing) and splits by subsystem, never by layer. Why: a crate is the compile unit, and a layer chain builds serially. Source: [project layout](../project-layout/SKILL.md).
- **Modules.** List each new module with one sentence on what it owns. Put the model, the port traits and the use cases of an area under `domain`, and name each adapter module for what it adapts. Say whether any module is a `shared` or `common` bucket, and name it for its concept instead. Why: a name that says only where code sits tells the reader nothing about what it does. Source: [project layout](../project-layout/SKILL.md).
- **Visibility.** Say which items are exported, and which are private or `pub(crate)`. Why: `pub` should then mean exported API. Source: [project layout](../project-layout/SKILL.md).
- **Wiring.** Say what `main` reads (input, configuration, the clock) and which adapters it builds and passes in. Why: the compiler checks the wiring, so no container is needed. Source: [project layout](../project-layout/SKILL.md).
- **Names.** Name each new type for what it is and let its module supply the context. A category word such as `Record` or `Manager` needs a reason in the design. Why: the path already names the context. Source: [naming](../naming/SKILL.md).

### Domain types

- **Values.** For each value with an invariant, give the newtype, the invariant, the fallible constructor and its error enum. Why: the invariant then has one source of truth. Source: [domain design](../domain-design/SKILL.md#values).
- **Entities.** For each entity, give its typed ID (`TypedUuid<Self>` when the ID is assigned before the store sees the entity, `Id<T>` when the store assigns it) and the private fields it exposes through getters. Why: IDs of different entities cannot then be swapped. Source: [domain design](../domain-design/SKILL.md#entities).
- **Aggregates.** For each aggregate, name the root, the children it owns by value, and the other aggregates it holds by ID. Every change that can break an invariant is a method on the root. Why: only the root can enforce a rule that spans its children. Source: [domain design](../domain-design/SKILL.md#aggregates).
- **State.** For each lifecycle, list the variants with the data each holds and the transitions between them as methods that return a result. Why: the enum makes invalid combinations unrepresentable. Source: [domain design](../domain-design/SKILL.md#state).
- **Behaviour.** For each operation, name the type that owns it, by the receiver cases in domain design: a type the crate owns, then a domain newtype, then an extension trait. Say which operations have no single receiver and so stay free functions. Why: the call reads as the value's behaviour. Source: [domain design](../domain-design/SKILL.md#shared-behaviour); [extension traits](../extension-traits/SKILL.md).
- **Events.** List the state changes that another module or a published contract reacts to, and who reacts. Say which state changes raise no event because nobody reacts to them. Why: an event nobody needs is dispatch to maintain. Source: [domain design](../domain-design/SKILL.md#domain-events).

### Boundaries

- **Ports.** List each port trait with the external boundary it stands for or the several real implementations it has. Say whether any port exists only to be mocked. Say which values, such as the current time, are read at the entry point and passed in. Why: a core that takes data needs no mocks. Source: [domain design](../domain-design/SKILL.md#shared-behaviour).
- **Wire and row types.** For each adapter, name the wire or row types it owns and how they convert into domain types at the edge. Say whether any domain type derives serde traits. Why: wire, storage and model evolve separately. Source: [project layout](../project-layout/SKILL.md); [dependency selection](../dependency-selection/SKILL.md).
- **Storage.** If the change stores data, name the persistence plugin the project selected, the operation that owns each transaction, how storage failures map to not found, conflict and unavailable, the migration that applies, and how an entity is restored. Why: these are the choices that lose data when they are made late. Source: [persistence](../persistence/SKILL.md); [domain design](../domain-design/SKILL.md#entities).

### Errors

- **Error enums.** List one error enum per fallible operation, with the outcomes it can produce as variants. Say how a lower error crosses each layer: inside a variant that names what failed, with the cause as the source. Say which operations share an enum, and why their outcomes are identical. Why: callers see exactly what can fail. Source: [error handling](../error-handling/SKILL.md).
- **Panics.** List every state the code treats as impossible and the reason it cannot occur. Say which failures a correct program can meet and so return a result. Why: the message records why the state is impossible. Source: [error handling](../error-handling/SKILL.md).

### Dependencies

- **Crates compared.** For each general-purpose need (parsing, IDs, errors, command-line arguments, dates, serialisation and the like), list the crates surveyed on crates.io with their latest release, recent commits and number of direct dependents, then the one chosen and why. Write `no crate found` when the survey finds none. Say whether an unreleased crate is pinned to a full commit. Why: a crate is tested by everyone who uses it, and the design records the comparison so review can check it. Source: [dependency selection](../dependency-selection/SKILL.md); [TJ Agents `work:design`](https://github.com/tj-agents/work/blob/4a05cc53dd081d25c48f3e787b899f2979da65c4/.agents/work/utility/design/SKILL.md) (decisions list the options considered).

### Tests and toolchain

- **Tests.** List the acceptance cases as things to observe, and for each the tier: a unit test in the file it tests, or the integration binary in `tests/it` with a module per area. Say which cases need a real adapter or an in-memory fake, and which need the real storage engine. Why: the design's tests are what the build is checked against. Source: [testing](../testing/SKILL.md); [persistence](../persistence/SKILL.md); [TJ Agents `work:design`](https://github.com/tj-agents/work/blob/4a05cc53dd081d25c48f3e787b899f2979da65c4/.agents/work/utility/design/SKILL.md).
- **Toolchain.** Say whether the change touches the edition, the toolchain pin, `rust-version`, feature flags or the CI gate. Say whether the design needs `unsafe`, which crates forbid. Why: a toolchain change affects every contributor. Source: [toolchain](../toolchain/SKILL.md).

An example design records its answers like this. The names and the comparison are made up.

```text
Modules:   domain::card (Card, Title, Status, CardEvent; ports.rs: CardStore; service.rs), sqlite, cli.
Types:     Title newtype (non-empty, at most 80 characters, TitleError); Card entity, TypedUuid<Card>; Status enum, Card::finish -> Result<(), FinishError>.
Ports:     CardStore, because the sqlite adapter is an external boundary; the clock is read in main and passed in.
Errors:    FinishError { AlreadyDone, Storage(#[source]) }; TitleError { Empty, TooLong }.
Crates:    thiserror (kept: maintained, most dependents); clap vs argh: clap, more dependents and subcommands needed.
Tests:     finishing a done card is refused (unit); a card survives a restart (integration, real SQLite).
```

## Check

For a Rust design, check that each decision above is answered or marked not applicable, and that each answer follows the convention linked beside it.
