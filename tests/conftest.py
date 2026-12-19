import subprocess
from pathlib import Path

import pytest

MARKETPLACE_URL = "https://github.com/tommystandards/marketplace.git"

PLUGINS = """\
name = "tommystandards"
display-name = "tommystandards"
owner = "tommystandards"
description = "A small stand-in for the tommystandards marketplace's list."

[plugins.rust]
repository = "rust"
match = ["Cargo.toml", "*.rs"]

[plugins.diesel]
repository = "rust"
path = "plugins/diesel"
dependencies = ["rust"]
"""


def git(root: Path, *args: str) -> None:
    subprocess.run(
        [
            "git",
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.org",
            "-C",
            str(root),
            *args,
        ],
        check=True,
        capture_output=True,
    )


@pytest.fixture(scope="session")
def marketplace_remote(tmp_path_factory: pytest.TempPathFactory) -> Path:
    remote = tmp_path_factory.mktemp("marketplace")
    git(remote, "init", "-q")
    (remote / "plugins.toml").write_text(PLUGINS, encoding="utf-8")
    git(remote, "add", "plugins.toml")
    git(remote, "commit", "-q", "-m", "List the plugins")
    return remote


@pytest.fixture(autouse=True)
def published_marketplace(
    marketplace_remote: Path, monkeypatch: pytest.MonkeyPatch
) -> Path:
    """Serve a local repository wherever the generator clones the marketplace.

    Git rewrites the marketplace's GitHub URL to this folder for every process the
    test starts. The socket block cannot catch a missed redirect, because the clone
    runs in a Git subprocess, so every test gets it.
    """
    monkeypatch.setenv("GIT_CONFIG_COUNT", "1")
    monkeypatch.setenv(
        "GIT_CONFIG_KEY_0", f"url.{marketplace_remote.as_uri()}.insteadOf"
    )
    monkeypatch.setenv("GIT_CONFIG_VALUE_0", MARKETPLACE_URL)
    return marketplace_remote
