import json
import tomllib
from pathlib import Path

import pytest

from rust_standards.scaffold import main


@pytest.mark.parametrize("library", [False, True])
def test_project_contents(tmp_path: Path, *, library: bool) -> None:
    arguments = [
        "--name",
        "example",
        "--destination",
        str(tmp_path),
        "--toolchain",
        "1.100.0",
    ]
    if library:
        arguments.extend(["--lib", "--description", "Example library"])
    assert main(arguments) == 0

    project = tmp_path / "example"
    plugin = "rust@tjentic-rust"
    assert json.loads((project / ".claude/settings.json").read_text(encoding="utf-8"))[
        "enabledPlugins"
    ] == {plugin: True}
    assert tomllib.loads((project / ".codex/config.toml").read_text(encoding="utf-8"))[
        "plugins"
    ] == {plugin: {"enabled": True}}
    assert (project / ".github/workflows/repository-standards.yml").is_file()
    assert (project / "src/lib.rs").is_file()
    assert (project / "src/main.rs").exists() is (not library)
    assert (project / "CLAUDE.md").read_text(encoding="utf-8").strip() == "@AGENTS.md"
    assert "https://github.com/tjentic/rust-standards" in (
        project / "AGENTS.md"
    ).read_text(encoding="utf-8")
    cargo = (project / "Cargo.toml").read_text(encoding="utf-8")
    assert 'rust-version = "1.100"' in cargo
    assert ('missing_docs = "warn"' in cargo) is library
    toolchain = (project / "rust-toolchain.toml").read_text(encoding="utf-8")
    assert f'channel = "{"stable" if library else "1.100.0"}"' in toolchain


def test_preview_and_existing_project(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    arguments = [
        "--name",
        "example",
        "--destination",
        str(tmp_path),
        "--toolchain",
        "1.100.0",
    ]
    assert main([*arguments, "--dry-run"]) == 0
    assert str(tmp_path / "example/Cargo.toml") in capsys.readouterr().out
    assert not (tmp_path / "example").exists()

    project = tmp_path / "example"
    project.mkdir()
    with pytest.raises(SystemExit, match="1"):
        main(arguments)
    assert "project already exists" in capsys.readouterr().err
    assert list(project.iterdir()) == []


def test_startup_delivers_every_convention_skill() -> None:
    root = Path(__file__).resolve().parents[1]
    loader = "${CLAUDE_PLUGIN_ROOT}/hooks/load_markdown.py"
    # Tool and maintainer skills load when invoked. Every other skill is a convention.
    on_request = {"new-project", "adopting-conventions"}
    for plugin in (root, *sorted((root / "plugins").iterdir())):
        skills = {path.parent.name for path in plugin.glob("skills/*/SKILL.md")}
        assert skills, plugin
        manifest = json.loads((plugin / "hooks/hooks.json").read_text("utf-8"))
        delivered: list[str] = []
        for group in manifest["hooks"]["SessionStart"]:
            for handler in group["hooks"]:
                delivered.extend(handler["args"][handler["args"].index(loader) + 1 :])
        assert sorted(delivered) == sorted(skills - on_request), plugin
        assert not (plugin / "standards/convention").exists()
    assert (root / "skills/domain-design/SKILL.md").is_file()
