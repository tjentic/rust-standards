---
name: code-excerpts
description: Use when quoting Rust source in a review, explanation or other written answer.
---

# Rust code excerpts

Quote each file in its own top-level `rust` block, never indented inside a list item, under a `path:line` line. Copy the code verbatim and replace `use` lists, derive and attribute noise, error-conversion boilerplate and other lines the point does not need with `...`.

`src/card/service.rs:42`

````rust
...
pub fn finish_card(card: &mut Card) -> Result<(), FinishError> {
    card.status = Status::Done;
    ...
}
````

## Check

Check each excerpt is verbatim and names its location.
