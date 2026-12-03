---
name: naming
description: Use when naming or renaming a Rust type, function, method, module or variable.
---

# Rust naming

## Type names

- Name a type with the clearest noun for what it is and let its module supply the context: `session::Handle`, `card::Title`, `card::FinishError`, not `session::SessionHandle`. The main type may equal its module (`card::Card`). Import types by path, call functions through their module (`service::finish_card`), and qualify a generic or clashing name (`card::Status`). This covers every item whatever its visibility; Clippy `module_name_repetitions = "warn"` checks only exported items, so review checks `pub(crate)` and private ones.
- Add a category word (`Record`, `Data`, `Model`, `Info`, `Details`, `Parts`, `Manager`, `Helper`, `Util`) only when it tells the reader something the rest of the name doesn't. When two representations of one concept coexist, add a qualifier that says how they differ: `session::Saved` holds a session's saved values, unchecked until restore, beside `session::Session`.
- Add a type for a concept, never only to satisfy a lint or carry arguments: first use or extend the domain type the values already form.

```rust
mod session {
    pub(crate) struct Handle { … }  // not SessionHandle: the module says "session"
    pub(crate) struct Saved { … }   // not SessionParts or SessionRecord: says how it differs from Session
}
```

## Other names

- Follow the API Guidelines naming chapter: acronyms are one word (`Uuid`); `as_` is a free borrow, `to_` builds a value, `into_` consumes; getters take no `get_` prefix; `iter`, `iter_mut`, `into_iter`; `new` is the primary constructor, `with_*` a variant, `from_*` a conversion. Clippy checks `wrong_self_convention`, `iter_without_into_iter` and `upper_case_acronyms`; `check-rust-standards` checks `get_` getters (RS012); review checks the rest.

## Check

Check that a new or renamed type's module supplies the context and any category word adds meaning.
