# Working on Rust standards

Read [README.md](README.md). Write each convention in full in the skill that
applies it, `skills/<subject>/SKILL.md`, with its checks after the rule; a
framework plugin's conventions go in `plugins/<name>/skills/`. Name every
convention skill in the plugin's `SessionStart` hook. Tool guides and the
adoption instruction are skills too; `standards/guide/` keeps the learning map
and teaching guide. Use the [adoption instruction](skills/adopting-conventions/SKILL.md)
for changes to a shared rule, including rules implemented by the generator.

Use Python 3.14 or newer and uv for the generator (plugin-template requires it). Follow the
[pinned Python standards](https://github.com/tjentic/python-standards/tree/8a3bf5a435227cfbc681d20e4a0286e7d8d30887/standards)
when changing its implementation or tests. Apply the
[Rust conventions](skills/) to generated Rust projects.

```sh
uv sync --locked
uv run --locked ruff format --check
uv run --locked ruff check
uv run --locked mypy
uv run --locked pytest
uv build
```
