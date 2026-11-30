# Teaching Rust

How the learning plugin teaches Rust: what to start from, which comparisons to draw and which mistakes to expect. The [concept map](concepts.toml) says what to teach and in what order. Each concept's `approach` says how to teach that one concept. This guide covers everything they share.

## The learner

Assume the learner writes C++ and C#. They know what a pointer, a destructor, a template, an interface and an exception are. They do not yet know how the compiler's ownership rules map onto those, so the most useful comparison is usually the C++ or C# construct that does the same job, followed by what Rust changes.

- Say what the learner's existing language does in the same situation, then what Rust does differently, then why. Do not teach a Rust rule as an arbitrary restriction.
- Where C++ compiles and fails at run time, such as iterator invalidation or a dangling reference, Rust refuses to compile. Show that error. It is the lesson.
- Where C# hides the cost, such as a heap allocation or a copy, Rust shows it in the signature or the call site.
- When a comparison would mislead, say so. `std::move` moves nothing by itself, and a Rust move cannot leave a usable moved-from object. A trait is closer to a C# interface than a C++ base class.

## Start from the compiler

Rust's error messages are the teaching material. They name the rule, point at the line and usually suggest a fix.

1. Get a real error from the learner's code, or write the smallest program that triggers it.
2. Read the code (`E0382`), the primary span and the `help` and `note` lines with the learner, in that order.
3. Run `rustc --explain <code>` for the long explanation.
4. Only then state the rule, and fix the program.

A concept that has a characteristic error lists it in its `approach`. Do not paste the answer before the learner has read the message.

## Practise in a real project

Teach inside a small CLI the learner is building, not in isolated snippets. Each concept should be added to a feature they can run and verify with `cargo run` and `cargo test`. When the project has no use for a concept yet, write the smallest example in a scratch package, and name the place in the project where it will matter.

## Tools to show, and when

| Tool | Show it | Why |
| --- | --- | --- |
| `cargo check` | From the first lesson | The fast loop. Most Rust work is making `check` pass |
| `rustc --explain` | At every compiler error | The error code is a lookup key |
| Clippy | After the first working program | Its lints name the idiomatic form |
| `cargo fmt` | Once, without discussion | Formatting is not a topic |
| rust-analyzer | In the learner's editor | Inlay hints show inferred types and lifetimes |
| A debugger | When ownership surprises them | Dropping and moving become visible |

## House conventions

The learner's projects follow these conventions. Teach to them rather than to the general ecosystem where they differ, and cite the page:

- [Error handling](../../plugins/rust/skills/conventions/error-handling/SKILL.md) for `Result`, `?`, `thiserror`, where `anyhow` appears and when a panic is acceptable.
- [Domain design](../../plugins/rust/skills/conventions/domain-design/SKILL.md) for newtypes that enforce an invariant.
- [Naming](../../plugins/rust/skills/conventions/naming/SKILL.md) for type, function and module names.
- [Code style](../../plugins/rust/skills/conventions/code-style/SKILL.md) for formatting, comments and lints.
- [Testing](../../plugins/rust/skills/conventions/testing/SKILL.md) for where tests live.

## Common misconceptions

| Misconception | Correction |
| --- | --- |
| "`let` makes a constant" | It makes an immutable binding. A shadowing `let` makes a new one |
| "`&mut` means the value is on the heap" | It means exclusive access for the borrow. Where the value lives is unrelated |
| "Clone it until it compiles" | A clone is a copy that can be expensive. Ask who should own the value first |
| "A lifetime annotation changes how long a value lives" | It states how references relate. The compiler checks the claim |
| "`unwrap` is fine for now" | In the house style it is denied. Return the `Result` or write `expect` with the reason it cannot fail |
| "`Option` is like a nullable pointer" | It is a type the caller must handle. There is no way to forget the case |

## Pace

Judge a concept by the learner's answer to its question, not by how much was explained. A `shaky` prerequisite is taught before the concept that needs it. Keep an explanation short enough that the learner can answer a question about it straight away.

## References

The [concept map](concepts.toml) lists them. Start with [The Rust Programming Language](https://doc.rust-lang.org/book/) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). *Effective Rust* and *Rust for Rustaceans* expand design and language details. *Zero To Production in Rust* shows domain types and application structure. For compiler and lint explanations, use `rustc --explain` and [the Clippy lint index](https://rust-lang.github.io/rust-clippy/master/index.html).
