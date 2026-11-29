---
name: adopting-conventions
description: Use when proposing, adopting or changing a shared Rust convention, or when a convention leaves a choice open or meets a project's own exceptions.
---

# Adopting Rust conventions

Propose a shared convention when a concrete problem recurs across Rust projects.
Describe the problem, the realistic options and the code or projects the rule would
affect. Cite the source behind the recommendation. Keep framework and dependency
choices with the projects that use them.

The maintainer decides whether to adopt the proposal. Record an accepted rule with
its rationale, source and date in the convention skill that owns the subject. Update
superseded guidance and any scaffold or lint configuration that implements the rule.
Keep undecided topics in the proposal until a rule has been agreed.

Use the [convention skills](../) for review and the [toolchain convention](../toolchain/SKILL.md)
for checks.

## Check

Respect the project's scope and explicit exceptions. When the conventions leave a choice open, describe the options.
