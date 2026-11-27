# Working on Rust standards

Read [README.md](README.md). Put each authored entry under
`standards/<kind>/`, with review rules in `standards/convention/`.
Keep the agent skill as an index of the applicable rules. Use the
[adoption instruction](standards/instruction/adopting-conventions.md) for
changes to a shared rule, including rules implemented by the generator.

Use Python 3.12 or newer and uv for the generator. Follow the
[pinned Python standards](https://github.com/tjdevkit/python-standards/tree/8a3bf5a435227cfbc681d20e4a0286e7d8d30887/standards)
when changing its implementation or tests. Apply the
[Rust conventions](standards/convention/) to generated Rust projects.

```sh
uv sync --locked
uv run --locked ruff format --check
uv run --locked ruff check
uv run --locked mypy
uv run --locked pytest
uv build
```
