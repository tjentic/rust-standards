---
name: code-style
description: Use when formatting or commenting Rust, documenting Rust items, or changing lint policy above the repository's Clippy configuration.
---

# Rust style

Owns formatting, comments, documentation, and the lint policy above the repository's clippy configuration.

- Clippy runs `all` and `pedantic` at warn, allowing `must_use_candidate`, `missing_errors_doc`, `missing_panics_doc`, `similar_names` and `too_many_lines`; warnings fail CI (`cargo clippy -- -D warnings`). `check-rust-standards` checks the lint table turns on `all` and `pedantic` (RS104); review checks the allowed lints.
- A library documents every exported item with a one-line summary, plus `# Errors` and `# Panics` where not obvious, under `missing_docs = "warn"` (required by RS104). An application documents only what needs it. Each doc says more than the name.

```toml
[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "warn"
```

## Check

Check the lint table and that docs add more than the name.
