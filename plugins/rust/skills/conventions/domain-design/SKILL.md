---
name: domain-design
description: Use when modelling Rust values, newtypes, entities, aggregates, enums, state transitions or domain events, or deciding which type or trait owns a behavior.
---

# Rust domain design

Owns how values, newtypes, entities, enums and state transitions are modelled, and how traits carry shared behaviour.

## Agreed

### Values

- An invariant-bearing value is a newtype with a private field, built only through a fallible associated
  function: `new -> Result<Self, XError>`, or a verb naming the work (`parse` for text, `decode` for bytes,
  `open` for a resource). `FromStr` and `TryFrom` are thin wrappers, added only when a caller needs them.
  Why: the invariant has one source of truth. Source: API Guidelines C-VALIDATE, C-CTOR; std `CString::new`.
- Read the inner value through a getter named for what it returns (`as_str`, `get`), `into_inner` to give up
  ownership, `AsRef` only for generic callers. Never `Deref`. Why: `Deref` leaks the inner type's whole API.
  Source: C-DEREF, C-CONV. `check-rust-standards` checks that no `domain` type implements `Deref` (RS007).
- Derive `Debug, Clone, PartialEq, Eq, Hash` on every value type; add `Copy` when it is small and owns no heap
  data, `PartialOrd, Ord` only when the order means something, `Default` only when a meaningful default
  exists. Why: other crates cannot add them later, and a derived `Default` can bypass `new`. Source:
  C-COMMON-TRAITS, Effective Rust Item 10.

### Entities

- An entity's ID is typed by the entity, so IDs of different entities cannot be swapped. A UUID assigned
  before the store sees the entity is `newtype_uuid::TypedUuid<Self>`: the entity implements
  `TypedUuidKind`, and the ID parses with `FromStr` and converts through `GenericUuid`. A number the store
  assigns is one generic `Id<T>`: a `u64` plus `PhantomData<fn() -> T>`, with `Debug`, `Clone`, `Copy`,
  `PartialEq`, `Eq` and `Hash` implemented by hand, since derive would bound `T`. No maintained crate
  provides typed integer IDs: `phantom_newtype` has had no release since 2019. Why: one definition for each
  form of ID, taken from a maintained crate where one exists. Source: `newtype-uuid` docs; `la_arena::Idx`;
  the Rustonomicon's `PhantomData` table; Tommy, 2026-11-29.
- An entity has private fields and an `id()` getter. It does not implement `PartialEq`; compare
  `a.id() == b.id()`. Why: structural equality calls two states of one entity different. Source: std
  `PartialEq` docs (books equal by ISBN), C-STRUCT-PRIVATE.
- An adapter rebuilds an entity from storage through `Type::restore(..) -> Result<Self, XError>`, which runs
  the same checks as the live operations by calling them. A launch's `restore` binds its stored session
  through `bind`, the method live code uses, so the host check has one source of truth. An entity with no
  invariant to check returns `Self`. `restore` takes its values positionally up to clippy's
  `too_many_arguments` limit of 7 (`Wait::restore(item, issue, candidate, generation, progress)`). Beyond
  that it takes one input struct named by the [type names rule](../naming/SKILL.md#type-names): the module
  supplies the noun and a qualifier names the difference, such as `session::Saved` for a session's saved
  values, unchecked until restore, not `Parts` or `Record`, which add nothing. Why: stored data was written by older code or
  another process, so it gets the live checks, and a second copy of them would drift. Source: TJentic
  listener `Wait::restore`; Tommy, 2026-11-29.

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

### Aggregates

- The root owns its children by value in private fields and exposes them read-only (`&[T]` or an iterator).
  Every change that can break an invariant is a `&mut self -> Result` method on the root. Other aggregates
  are held by their ID (`Id<T>` or `TypedUuid<T>`); no `Rc` or `RefCell` inside, which
  `check-rust-standards` checks across `domain` (RS007). Why: only the root can enforce a rule spanning its
  children. Source: the Book 18.1 (`AveragedCollection`) and 15.6.

### State

- Lifecycle state is a data-carrying enum field whose variants hold only their own data. Transitions are
  `&mut self -> Result<(), XError>` methods that match the current variant. Typestate is only for builders
  and protocols driven within one scope. Why: stored state is a runtime value, and the enum makes invalid
  combinations unrepresentable. Source: kornel on users.rust-lang.org, Cliffle's typestate post.

### Shared behaviour

- Accept a capability through generics (`impl Trait`, `<T: Trait>`); use `dyn Trait` only for a mixed
  collection or to erase a type at a boundary. Share behaviour through small traits with default methods.
  Why: generics inline and allocate nothing, and Rust has no inheritance. Source: Effective Rust Items 12–13,
  the Book 18.1–18.2.
- Behaviour has a receiver. A function whose work centres on one value is a method of that value's type,
  never a free function taking it, by the first case that fits:
  1. A type the crate owns (`State`, `Answer`): an inherent method (`state.check(…)`, `answer.install(…)`).
  2. A value the crate does not own that carries a domain meaning (a path that is the publication record, a
     string that is a commit): a domain newtype owning that meaning (`publication.revision()`,
     `Commit::parse(text)`), never an extension method, which would offer it on every `Path` or `String`.
  3. Behaviour true of every value of a foreign type (`Path`, `SystemTime`): a method on an extension trait
     (`path.stamp()`, `time.is_recent(now, window)`), written with `easy-ext`'s `#[ext]` as the
     [extension traits convention](../extension-traits/SKILL.md) describes.

  A free function remains only for work with no single receiver, such as a network request built from
  arguments. Check every new free function against these cases when writing and when reviewing. Why: the call
  reads as the value's behaviour, as a C# extension member does, and a domain type keeps its meaning off
  unrelated values. Source: RFC 445; `itertools::Itertools`; the Book 5.3; Tommy, 2026-11-21.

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
- A port trait exists only for an external boundary (storage, terminal, network) or several real
  implementations, never only to mock. Values such as the current time are read at the entry point and
  passed in; tests use real adapters or in-memory fakes. Why: a core that takes data needs no mocks. Source:
  matklad, "How to Test"; the faux README. `check-rust-standards` checks that `domain` reads no clock
  (RS007).

### Domain events

- Only a state change another module or a published contract reacts to raises a domain event. An
  intent-named method pushes it onto the entity's private event buffer; the repository's `save`, the
  aggregate's only write path, drains the buffer into the outbox inside its transaction. Why: dispatch cannot
  be forgotten and composes across nested methods, with no ORM hook to do it. Source: house decision,
  mirroring the .NET `domain-events` contract.

## Check

- For an invariant, state transition or failure path, check which type owns the behavior and how the operation reports its distinct outcomes. [Error handling](../error-handling/SKILL.md)
- For an adapter that rebuilds an entity from storage, check that `restore` runs the live operations' checks. [Persistence](../persistence/SKILL.md)
