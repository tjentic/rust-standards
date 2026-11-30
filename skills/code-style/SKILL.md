---
name: code-style
description: Use when naming or renaming a Rust type, function or module, formatting or commenting Rust, or changing lint policy above the repository's Clippy configuration.
---

# Rust style

Owns naming, formatting, comments, and the lint policy above the repository's clippy configuration.

## Agreed

### Type names

- Name a type with the clearest noun for what it is and let its module supply the context: `session::Handle`,
  `card::Title`, `card::FinishError`, not `session::SessionHandle`. The main type may equal its module
  (`card::Card`). Import types by path, call functions through their module (`service::finish_card`), and
  qualify a generic or clashing name (`card::Status`). The rule covers every item whatever its visibility.
  Clippy `module_name_repetitions = "warn"` checks only exported items, so review checks `pub(crate)` and
  private ones. Why: the path already names the context, and repeating it says nothing new. Source: RFC 356
  (`io::Error`); the Book 7.4; Tommy's C++ style rule, 2026-09-27; Tommy, 2026-11-29.
- Add a category word (`Record`, `Data`, `Model`, `Info`, `Details`, `Parts`, `Manager`, `Helper`, `Util`)
  only when it tells the reader something the rest of the name doesn't; never add one as padding. When two
  representations of one concept coexist, add a qualifier that says how they differ: `session::Saved` holds
  a session's saved values, unchecked until restore, beside `session::Session`. Why: a word that only names
  the kind of declaration repeats what the code already shows, while one that adds meaning earns its place.
  Source: Tommy's C++ style rule, 2026-09-27; Tommy, 2026-11-29 and 2026-11-30 ("not necessarily banned, if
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
  C-CONV, C-GETTER, C-ITER, C-CTOR.

### Lints and documentation

- Clippy runs `all` and `pedantic` at warn, allowing `must_use_candidate`, `missing_errors_doc`,
  `missing_panics_doc`, `similar_names` and `too_many_lines`; warnings fail CI. Why: pedantic teaches idioms
  once its noisiest lints are off. Enforced by `cargo clippy -- -D warnings`.
  Source: ruff and uv `[workspace.lints]`.
- A library documents every exported item with a one-line summary, plus `# Errors` and `# Panics` where not
  obvious, under `missing_docs = "warn"`. An application documents only what needs it. No doc restates a
  name. Exported documentation presence is enforced by rustc `missing_docs`.
  Source: API Guidelines documentation chapter.

```toml
[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "warn"
```

## Check

For a new or renamed type, whatever its visibility, check that its module supplies the context and that any category word in the name adds meaning.
