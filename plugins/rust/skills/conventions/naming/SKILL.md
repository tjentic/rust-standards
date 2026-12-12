---
name: naming
description: Use when naming or renaming any Rust type, function, method, module, field or variable, including while writing new code.
---

# Rust naming

Owns how Rust items are named.

## Type names

- Name a type with the clearest noun for what it is and let its module supply the context: `session::Handle`, `card::FinishError`, not `session::SessionHandle`. The main type may equal its module (`card::Card`). Import types by path, call functions through their module (`service::finish_card`), and qualify a generic or clashing name (`card::Status`). This covers every item at any visibility: Clippy `module_name_repetitions = "warn"` checks exported items, review the rest.
- Add a category word (`Record`, `Data`, `Model`, `Info`, `Details`, `Parts`, `Manager`, `Helper`, `Util`) only when it tells the reader something the rest of the name doesn't. Name a second representation of one concept by how it differs: `session::Saved`, a session's saved values unchecked until restore, beside `session::Session`, not `SessionRecord`.
- Add a type only for a concept the domain has, first using or extending the domain type the values already form.

## Other names

- Follow the API Guidelines naming chapter: acronyms are one word (`Uuid`); `as_` is a free borrow, `to_` builds a value, `into_` consumes; getters have no `get_` prefix; `iter`, `iter_mut`, `into_iter`; `new` is the primary constructor, `with_*` a variant, `from_*` a conversion. Clippy checks `wrong_self_convention`, `iter_without_into_iter` and `upper_case_acronyms`; `check-rust-standards` checks `get_` getters (RS012); review checks the rest.

## Check

Check that a new or renamed type's module supplies the context and any category word adds meaning.
