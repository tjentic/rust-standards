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
  Source: C-DEREF, C-CONV.
- Derive `Debug, Clone, PartialEq, Eq, Hash` on every value type; add `Copy` when it is small and owns no heap
  data, `PartialOrd, Ord` only when the order means something, `Default` only when a meaningful default
  exists. Why: other crates cannot add them later, and a derived `Default` can bypass `new`. Source:
  C-COMMON-TRAITS, Effective Rust Item 10.

### Entities

- Entity IDs share one generic `Id<T>`: a `u64` plus `PhantomData<fn() -> T>`, with `Debug`, `Clone`,
  `Copy`, `PartialEq`, `Eq` and `Hash` implemented by hand, since derive would bound `T`. An entity holds
  `Id<Self>`. Why: one definition, and IDs of different entities cannot be swapped. Source: `la_arena::Idx`,
  the Rustonomicon's `PhantomData` table.
- An entity has private fields and an `id()` getter. It does not implement `PartialEq`; compare
  `a.id() == b.id()`. Why: structural equality calls two states of one entity different. Source: std
  `PartialEq` docs (books equal by ISBN), C-STRUCT-PRIVATE.

### Aggregates

- The root owns its children by value in private fields and exposes them read-only (`&[T]` or an iterator).
  Every change that can break an invariant is a `&mut self -> Result` method on the root. Other aggregates
  are held as `Id<T>`; no `Rc` or `RefCell` inside. Why: only the root can enforce a rule spanning its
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
     named `<Type>Ext` (`path.stamp()`, `time.is_recent(now, window)`). The trait stays private beside its
     callers and moves to the module owning the concept once a second module needs it.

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

trait PathExt { fn stamp(&self); }                                           // 3: any Path
impl PathExt for Path { fn stamp(&self) { … } }
```
- A port trait exists only for an external boundary (storage, terminal, network) or several real
  implementations, never only to mock. Values such as the current time are read at the entry point and
  passed in; tests use real adapters or in-memory fakes. Why: a core that takes data needs no mocks. Source:
  matklad, "How to Test"; the faux README.

### Domain events

- Only a state change another module or a published contract reacts to raises a domain event. An
  intent-named method pushes it onto the entity's private event buffer; the repository's `save`, the
  aggregate's only write path, drains the buffer into the outbox inside its transaction. Why: dispatch cannot
  be forgotten and composes across nested methods, with no ORM hook to do it. Source: house decision,
  mirroring the .NET `domain-events` contract.
