---
name: naming
description: Use when naming or renaming a Rust type, function, method, module or variable.
---

# Rust naming

Owns how Rust items are named.

## Agreed

### Type names

- Name a type with the clearest noun for what it is and let its module supply the context: `session::Handle`,
  `card::Title`, `card::FinishError`, not `session::SessionHandle`. The main type may equal its module
  (`card::Card`). Import types by path, call functions through their module (`service::finish_card`), and
  qualify a generic or clashing name (`card::Status`). The rule covers every item whatever its visibility.
  Clippy `module_name_repetitions = "warn"` checks only exported items, so review checks `pub(crate)` and
  private ones. Why: the path already names the context, and repeating it says nothing new. Source: RFC 356
  (`io::Error`); the Book 7.4; Tommy, 2026-11-29.
- Add a category word (`Record`, `Data`, `Model`, `Info`, `Details`, `Parts`, `Manager`, `Helper`, `Util`)
  only when it tells the reader something the rest of the name doesn't; never add one as padding. When two
  representations of one concept coexist, add a qualifier that says how they differ: `session::Saved` holds
  a session's saved values, unchecked until restore, beside `session::Session`. Why: a word that only names
  the kind of declaration repeats what the code already shows, while one that adds meaning earns its place.
  Source: Tommy, 2026-11-29 and 2026-11-30 ("not necessarily banned, if
  they are needed then sure add, but dont add if it doesnt add value").
- Don't add a type only to satisfy a lint or to carry arguments. First check whether the values form a concept
  the domain already has, and use or extend that type. Why: a type made for a lint has no concept to name, so it
  ends up named `SessionParts`. Source: Tommy, 2026-11-29.

```rust
mod session {
    pub(crate) struct Handle { … }  // not SessionHandle: the module says "session"
    pub(crate) struct Saved { … }   // not SessionParts or SessionRecord: says how it differs from Session
}
```

### Other names

- Names follow the API Guidelines naming chapter whole: acronyms are one word (`Uuid`); `as_` is a free borrow,
  `to_` builds a value, `into_` consumes; getters take no `get_` prefix; `iter`, `iter_mut`, `into_iter`;
  `new` is the primary constructor, `with_*` a variant, `from_*` a conversion. Source: API Guidelines C-CASE,
  C-CONV, C-GETTER, C-ITER, C-CTOR. Clippy checks conversion names (`wrong_self_convention`), an `iter`
  method without `IntoIterator` (`iter_without_into_iter`) and fully capitalised acronyms
  (`upper_case_acronyms`); `check-rust-standards` checks `get_` getters (RS012). Review checks the rest.

## Check

For a new or renamed type, whatever its visibility, check that its module supplies the context and that any category word in the name adds meaning.
