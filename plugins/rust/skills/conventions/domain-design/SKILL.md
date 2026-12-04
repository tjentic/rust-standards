---
name: domain-design
description: Use when modelling Rust values, newtypes, entities, aggregates, enums, state transitions or domain events, or deciding which type or trait owns a behavior.
---

# Rust domain design

Owns how values, newtypes, entities, enums and state transitions are modelled, and how traits carry shared behaviour.

## Values

- Make an invariant-bearing value a newtype with a private field, built only by a fallible associated function: `new -> Result<Self, XError>`, or a verb for the work (`parse` text, `decode` bytes, `open` a resource). Add `FromStr` or `TryFrom` as a thin wrapper only when a caller needs it.
- Expose the inner value through a getter named for what it returns (`as_str`, `get`), `into_inner` to give up ownership, and `AsRef` only for generic callers. Keep the inner type's API private: no `Deref` (RS007).
- Derive `Debug, Clone, PartialEq, Eq, Hash` on every value type; add `Copy` when small and heap-free, `PartialOrd, Ord` when the order means something, `Default` when a meaningful default exists.

## Entities

- Type an entity's ID by the entity. A UUID assigned before the store sees the entity is `newtype_uuid::TypedUuid<Self>`: the entity implements `TypedUuidKind`, and the ID parses with `FromStr` and converts through `GenericUuid`. A number the store assigns is one generic `Id<T>`: a `u64` plus `PhantomData<fn() -> T>`, with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash` implemented by hand, since derive would bound `T`.
- Give an entity private fields and an `id()` getter, and compare entities by identity, `a.id() == b.id()`, without implementing `PartialEq`.
- An adapter rebuilds an entity through `Type::restore(..) -> Result<Self, XError>`, which calls the live operations to run their checks (a launch's `restore` binds its stored session through `bind`). An entity with no invariant returns `Self`. `restore` takes values positionally up to clippy's `too_many_arguments` limit of 7, and beyond that one input struct named by the [type names rule](../naming/SKILL.md#type-names), such as `session::Saved`.

```rust
pub(crate) fn restore(id: LaunchId, …, session: Option<Handle>) -> Result<Self, BindError> {
    let mut launch = Self { id, …, session: None };
    if let Some(session) = session {
        launch.bind(session)?;                                  // the live check, not a copy
    }
    Ok(launch)
}
```

## Aggregates

- The root owns its children by value in private fields and exposes them read-only (`&[T]` or an iterator). Make every change that can break an invariant a `&mut self -> Result` method on the root.
- Hold other aggregates by ID (`Id<T>` or `TypedUuid<T>`), with no `Rc` or `RefCell` inside the aggregate (RS007).

## State

- Model lifecycle state as a data-carrying enum field whose variants hold only their own data. Write transitions as `&mut self -> Result<(), XError>` methods that match the current variant. Use typestate only for builders and protocols driven within one scope.

## Shared behaviour

- Accept a capability through generics (`impl Trait`, `<T: Trait>`), and `dyn Trait` only for a mixed collection or to erase a type at a boundary. Share behaviour through small traits with default methods.
- Make a function centred on one value a method, on the first receiver that fits:
  1. A type the crate owns (`State`, `Answer`): an inherent method (`state.check(…)`).
  2. A foreign value with a domain meaning (a path that is the publication record, a string that is a commit): a domain newtype that wraps the foreign value and owns that meaning (`publication.revision()`, `Commit::parse(text)`), so the behaviour sits on the newtype, not on the foreign type.
  3. Behaviour true of every value of a foreign type (`Path`, `SystemTime`): an extension trait method (`path.stamp()`) written with `easy-ext`'s `#[ext]` per [extension traits](../extension-traits/SKILL.md).

  Keep a free function only for work with no single receiver, such as a network request built from arguments. Check every new free function against these cases.

```rust
impl State { fn check(&self, host: Host) -> Result<Option<Update>, CheckError> { … } } // 1
pub(crate) struct Publication { path: PathBuf }                                          // 2
impl Publication { pub(crate) fn revision(&self) -> Option<String> { … } }
#[ext(PathExt)] impl Path { fn stamp(&self) { … } }                                      // 3
```

- Add a port trait only for an external boundary (storage, terminal, network) or several real implementations, not just to mock. Read values such as the current time at the entry point and pass them in; test with real adapters or in-memory fakes. RS007 checks `domain` reads no clock.

## Domain events

- Raise a domain event only for a state change another module or a published contract reacts to. An intent-named method pushes it onto the entity's private event buffer; the repository's `save`, the aggregate's only write path, drains the buffer into the outbox inside its transaction.

## Check

Check which type owns each invariant, transition and failure path, how it reports distinct outcomes ([error handling](../error-handling/SKILL.md)), and that `restore` runs the live checks ([persistence](../persistence/SKILL.md)).
