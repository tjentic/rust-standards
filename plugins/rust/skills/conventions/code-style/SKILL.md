---
name: code-style
description: Use when formatting or commenting Rust, documenting Rust items, or changing lint policy above the repository's Clippy configuration.
---

# Rust style

Owns formatting, comments, documentation, and the lint policy above the repository's clippy configuration.

## Agreed

### Lints and documentation

- Clippy runs `all` and `pedantic` at warn, allowing `must_use_candidate`, `missing_errors_doc`,
  `missing_panics_doc`, `similar_names` and `too_many_lines`; warnings fail CI. Why: pedantic teaches idioms
  once its noisiest lints are off. Enforced by `cargo clippy -- -D warnings`; `check-rust-standards` checks
  the lint table turns on `all` and `pedantic` (RS104); review checks the allowed lints.
  Source: ruff and uv `[workspace.lints]`.
- A library documents every exported item with a one-line summary, plus `# Errors` and `# Panics` where not
  obvious, under `missing_docs = "warn"`. An application documents only what needs it. No doc restates a
  name. Exported documentation presence is enforced by rustc `missing_docs`, which `check-rust-standards`
  requires of a library (RS104).
  Source: API Guidelines documentation chapter.

```toml
[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "warn"
```

## Check

Check that the Clippy table turns on `all` and `pedantic` with only the listed lints allowed and that warnings fail CI, and that a library documents every exported item with a summary and its `# Errors` and `# Panics`, without restating a name.
