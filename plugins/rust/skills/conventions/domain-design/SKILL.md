---
name: domain-design
description: Use when modelling Rust values, newtypes, entities, aggregates, enums, state transitions or domain events, or deciding which type or trait owns a behavior.
---

# Rust domain design

Owns how values, newtypes, entities, enums and state transitions are modelled, and how traits carry shared behaviour.

## Values

- An invariant-bearing value is a newtype with a private field, built only through a fallible associated function: `new -> Result<Self, XError>`, or a verb naming the work (`parse` for text, `decode` for bytes, `open` for a resource). `FromStr` and `TryFrom` are thin wrappers, added only when a caller needs them.
- Read the inner value through a getter named for what it returns (`as_str`, `get`), `into_inner` to give up ownership, `AsRef` only for generic callers. Never implement `Deref`, which leaks the inner type's API (RS007).
- Derive `Debug, Clone, PartialEq, Eq, Hash` on every value type; add `Copy` when small and heap-free, `PartialOrd, Ord` only when the order means something, `Default` only when a meaningful default exists.

## Entities

- An entity's ID is typed by the entity. A UUID assigned before the store sees the entity is `newtype_uuid::TypedUuid<Self>`: the entity implements `TypedUuidKind`, and the ID parses with `FromStr` and converts through `GenericUuid`. A number the store assigns is one generic `Id<T>`: a `u64` plus `PhantomData<fn() -> T>`, with `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Hash` implemented by hand, since derive would bound `T`.
- An entity has private fields and an `id()` getter and does not implement `PartialEq`; compare by identity, `a.id() == b.id()`.
- An adapter rebuilds an entity from storage through `Type::restore(..) -> Result<Self, XError>`, which runs the live operations' checks by calling them (a launch's `restore` binds its stored session through `bind`). An entity with no invariant returns `Self`. `restore` takes values positionally up to clippy's `too_many_arguments` limit of 7; beyond that it takes one input struct named by the [type names rule](../naming/SKILL.md#type-names), such as `session::Saved`.

```rust
impl Launch {
    pub(crate) fn restore(id: LaunchId, …, session: Option<Handle>) -> Result<Self, BindError> {
        let mut launch = Self { id, …, session: None };
        if let Some(session) = session {
            launch.bind(session)?;                            // the live check, not a copy
        }
        Ok(launch)
    }
}

impl Session {
    pub(crate) fn restore(saved: Saved) -> Result<Self, LinkedTwice> { … } // more than 7 values
}
```

## Aggregates

- The root owns its children by value in private fields and exposes them read-only (`&[T]` or an iterator). Every change that can break an invariant is a `&mut self -> Result` method on the root.
- Other aggregates are held by ID (`Id<T>` or `TypedUuid<T>`); no `Rc` or `RefCell` inside (RS007).

## State

- Lifecycle state is a data-carrying enum field whose variants hold only their own data. Transitions are `&mut self -> Result<(), XError>` methods that match the current variant. Typestate is only for builders and protocols driven within one scope.

## Shared behaviour

- Accept a capability through generics (`impl Trait`, `<T: Trait>`); use `dyn Trait` only for a mixed collection or to erase a type at a boundary. Share behaviour through small traits with default methods.
- Behaviour has a receiver. A function centred on one value is a method of that value's type, by the first case that fits:
  1. A type the crate owns (`State`, `Answer`): an inherent method (`state.check(…)`).
  2. A value the crate does not own that carries a domain meaning (a path that is the publication record, a string that is a commit): a domain newtype owning that meaning (`publication.revision()`, `Commit::parse(text)`), never an extension method, which would offer it on every `Path` or `String`.
  3. Behaviour true of every value of a foreign type (`Path`, `SystemTime`): an extension trait method (`path.stamp()`), written with `easy-ext`'s `#[ext]` per [extension traits](../extension-traits/SKILL.md).

  A free function remains only for work with no single receiver, such as a network request built from arguments. Check every new free function against these cases.

```rust
impl State {
    fn check(&self, host: Host) -> Result<Option<Update>, CheckError> { … } // 1: owned type
}

pub(crate) struct Publication { path: PathBuf }                             // 2: domain meaning
impl Publication {
    pub(crate) fn revision(&self) -> Option<String> { … }
}

#[ext(PathExt)]                                                       // 3: any Path
impl Path { fn stamp(&self) { … } }
```

- A port trait exists only for an external boundary (storage, terminal, network) or several real implementations, never only to mock. Values such as the current time are read at the entry point and passed in; tests use real adapters or in-memory fakes. RS007 checks `domain` reads no clock.

## Domain events

- Only a state change another module or a published contract reacts to raises a domain event. An intent-named method pushes it onto the entity's private event buffer; the repository's `save`, the aggregate's only write path, drains the buffer into the outbox inside its transaction.

## Check

- For an invariant, state transition or failure path, check which type owns the behavior and how the operation reports its distinct outcomes. [Error handling](../error-handling/SKILL.md)
- For an adapter that rebuilds an entity from storage, check that `restore` runs the live operations' checks. [Persistence](../persistence/SKILL.md)
