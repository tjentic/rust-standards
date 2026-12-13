# RS013: raw SQL built with `format!`

| Fact | Value |
| --- | --- |
| Status | Proposed 4 Dec 2026. The rule shipped in #37, so this page records it and waits for Tommy's acceptance |
| Level | Brief: a checker rule and a convention change in a publisher |
| Owner | Tommy |
| Changes | `check-rust-standards` RS013, `diesel:persistence`, the README rule table |
| Links | [tommystandards/rust-standards#37](https://github.com/tommystandards/rust-standards/pull/37) |

### In 30 seconds

- RS013 flags Diesel's `sql_query` given a `format!` string written inline.
- SQL whose variable part cannot be bound is written as a `match` over string constants, never from input.
- Review catches the forms the checker cannot see.

---

## 1. Requirements

| Part | Content |
| --- | --- |
| Problem | A `format!` string given to `sql_query` puts a value into the statement unbound. The convention said to bind each value but no check enforced it. |
| For | Agents, contributors and reviewers of raw Diesel SQL. |
| Goals | The checker reports a `format!` string given directly to Diesel's `sql_query`. A reader knows how to write SQL whose variable part cannot be bound, such as a table name. |
| Non-goals | Catching a `format!` moved into a `let` or any other construction of a statement. Review checks those. |
| Constraints | The checker reads syntax only. |
| Done when | `sql_query(format!(..))` and `diesel::sql_query(&format!(..))` are reported. `sql_query` given a literal or a `match` over string constants is not, nor is another library's `sql_query`. |
| Blast radius | B1 yes. B2 yes: the rule and the convention. B4 yes: every repository that runs the checker fails on a new finding. B3 and B5 no. Level: brief. |
| Open questions | None. |

---

## 2. Design

| Question | Answer |
| --- | --- |
| Which calls | `diesel::sql_query`, `diesel::dsl::sql_query`, and a bare `sql_query` in a file that imports it from `diesel` or `diesel::dsl`. |
| Which arguments | A `format!` call as the first argument, borrowed, in parentheses or grouped. |
| What to do instead | Bind each value with `.bind`. For a variable part that cannot be bound, choose the whole statement with a `match` over a fixed set of string constants, never from input. |
| Where it is stated | `diesel:persistence` states the rule, the RS013 message repeats it and the README row summarises it. |

| Choice | Chosen | Alternative and why not |
| --- | --- | --- |
| Flag only the inline form | Yes | Following a statement built elsewhere needs data flow, which a syntax-only checker lacks. |

Rust checklist: modules are `domain/source/scan.rs`, which collects the calls, and `domain/source/rules.rs`, which reports them; tests are the cases in section 3; the rest is unchanged. Python checklist: unchanged.

---

## 3. Tests

Each done-when case is a test in `tests/it/sources.rs`.
