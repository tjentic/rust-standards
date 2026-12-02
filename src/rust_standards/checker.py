"""Check a Rust project against the Rust standards that need no judgment."""

import argparse
import os
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path

from rust_standards import manifests, modules, source_rules
from rust_standards.diagnostic import Diagnostic
from rust_standards.manifests import CheckerError

__all__ = ["CheckerError", "Diagnostic", "check", "main"]

_EXCLUDED_DIRECTORIES = {".git", ".worktrees", "target", "node_modules"}


def _git_files(root: Path) -> set[Path] | None:
    try:
        result = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-co", "--exclude-standard", "-z"],
            capture_output=True,
            timeout=30,
            check=False,
        )
    except FileNotFoundError:
        return None
    except (OSError, subprocess.TimeoutExpired) as error:
        raise CheckerError(f"git ls-files failed: {error}") from error
    if result.returncode:
        if b"not a git repository" in result.stderr:
            return None
        detail = result.stderr.decode(errors="replace").strip()
        raise CheckerError(f"git ls-files failed: {detail}")
    return {Path(os.fsdecode(name)) for name in result.stdout.split(b"\0") if name}


def _walked_files(root: Path) -> set[Path]:
    files: set[Path] = set()
    for directory, folders, names in root.walk():
        folders[:] = [name for name in folders if name not in _EXCLUDED_DIRECTORIES]
        files.update((directory / name).relative_to(root) for name in names)
    return files


def authored_files(root: Path) -> set[Path]:
    """Git's tracked and unignored files, or every file when `root` is not in Git."""
    listed = _git_files(root)
    files = _walked_files(root) if listed is None else listed
    return {
        path
        for path in files
        if _EXCLUDED_DIRECTORIES.isdisjoint(path.parts)
        and (root / path).is_file()
        and not (root / path).is_symlink()
    }


def check(root: Path) -> list[Diagnostic]:
    """Every breach of the mechanical Rust standards in the project at `root`."""
    root = root.resolve()
    if not root.is_dir():
        raise CheckerError(f"root is not a directory: {root}")
    files = authored_files(root)
    found = manifests.read_manifests(root, files)
    packages = manifests.packages(found, files)
    applications = {
        package.workspace.path if package.workspace else package.manifest.path
        for package in packages
        if package.is_application
    }

    diagnostics: list[Diagnostic] = []
    for manifest in found.values():
        diagnostics.extend(manifests.dependency_diagnostics(manifest))
    for package in packages:
        scope = package.workspace.path if package.workspace else package.manifest.path
        diagnostics.extend(
            manifests.package_diagnostics(
                root, package, application_workspace=scope in applications
            )
        )
        diagnostics.extend(
            source_rules.integration_layout(package.files, package.directory)
        )
        for source in modules.source_files(root, package):
            for rule in source_rules.RULES:
                diagnostics.extend(rule(source))
    return sorted(
        set(diagnostics),
        key=lambda item: (item.path.as_posix(), item.line, item.rule, item.message),
    )


def main(arguments: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True, help="project directory")
    parsed = parser.parse_args(arguments)
    try:
        diagnostics = check(parsed.root)
    except CheckerError as error:
        print(error, file=sys.stderr)
        return 2
    for diagnostic in diagnostics:
        print(diagnostic)
    return 1 if diagnostics else 0


if __name__ == "__main__":
    raise SystemExit(main())
