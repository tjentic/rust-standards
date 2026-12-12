---
name: code-style
description: "Use when writing, editing or reviewing any Rust code: formatting, comments, doc comments, lint attributes such as #[allow], or the lint policy in Cargo.toml or clippy.toml."
---

# Rust style

Owns formatting, comments, documentation, and the lint policy above the repository's clippy configuration.

- Clippy runs `all` and `pedantic` at warn, allowing `must_use_candidate`, `missing_errors_doc`, `missing_panics_doc`, `similar_names` and `too_many_lines`; warnings fail CI (`cargo clippy -- -D warnings`). `check-rust-standards` checks the lint table turns on `all` and `pedantic` (RS104); review checks the allowed lints.
- In a library, document every exported item with a one-line summary, plus `# Errors` and `# Panics` where not obvious, under `missing_docs = "warn"` (RS104). In an application, document only what needs it. Make each doc say more than the name.

```toml
[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
module_name_repetitions = "warn"
```

## Check

Check the lint table and that docs add more than the name.
