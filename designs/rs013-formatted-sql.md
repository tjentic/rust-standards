# RS013: raw SQL built with `format!`

| Fact | Value |
| --- | --- |
| Status | Proposed 4 Dec 2026 |
| Level | Brief: a new checker rule and a convention change in a publisher (B2), reverts cleanly |
| Owner | Tommy |
| Changes | `check-rust-standards` RS013, `diesel:persistence`, the README rule table |
| Links | [tjentic/rust-standards#37](https://github.com/tjentic/rust-standards/pull/37) |

### In 30 seconds

- RS013 flags Diesel's `sql_query` given a `format!` string written inline.
- SQL whose variable part cannot be bound is written as a `match` over string constants, never from input.
- Review catches the forms the checker cannot see.

---

## 1. Requirements

| Part | Content |
| --- | --- |
| Problem | A `format!` string given to `sql_query` carries any value into the statement unbound, which is how SQL injection enters. The convention said to bind each value but no check enforced it. |
| For | Agents and contributors writing raw SQL with Diesel, and reviewers of it. |
| Goals | The checker reports a `format!` string given directly to Diesel's `sql_query`. A reader knows how to write SQL whose variable part cannot be bound, such as a PRAGMA value or a table name. |
| Non-goals | Catching a `format!` moved into a `let`, or any other construction of a statement. Review checks those. |
| Constraints | The checker reads syntax only, with no type information. |
| Done when | `sql_query(format!(..))` and `diesel::sql_query(&format!(..))` are reported; `sql_query` with a literal, or with a statement chosen by a `match` over string constants, is not; another library's `sql_query` is not. |
| Blast radius | B1 yes. B2 yes: every repository that runs the checker fails on a new finding, and every session that loads `diesel:persistence` reads the rule. B3 and B5 no. |

## 2. Design

| Question | Answer |
| --- | --- |
| Which calls count | `diesel::sql_query`, `diesel::dsl::sql_query`, and a bare `sql_query` in a file that imports it from `diesel`, `diesel::dsl` or either item path. |
| Which arguments count | A `format!` macro call as the first argument, borrowed, in parentheses or grouped. |
| What the rule says to do | Bind each value with `.bind`. For SQL whose variable part cannot be bound, choose the statement with a `match` over a fixed set of string constants, never from input. |
| Where the rule is stated | `diesel:persistence` states it, the RS013 message points to it, and the README row summarises it. |

| Choice | Chosen | Rejected because |
| --- | --- | --- |
| Flag only the inline form | Yes | The checker reads syntax only, so it has no data flow to follow a statement built elsewhere. |
| Add a per-line suppression | No | A suppression lets any string through. The `match` form is the compliant way. |

## 3. Tests

The integration tests cover each done-when case in `tests/it/sources.rs`.

## 4. Risks

A statement built in a `let` with `format!` passes the checker. The skill says never to build it with `format!`, and review checks it.
