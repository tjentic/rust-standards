"""Read Cargo packages and check their manifests, toolchain pins and lint settings."""

import re
import tomllib
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

from rust_standards.diagnostic import Diagnostic
from rust_standards.errors import RustStandardsError

type Table = dict[str, object]

_EXACT = re.compile(r"(\d+)\.(\d+)\.\d+")
_MINOR = re.compile(r"(\d+)\.(\d+)")
_COMMIT = re.compile(r"[0-9a-f]{40}")
_LEVELS = ("allow", "warn", "deny", "forbid")
_DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


class CheckerError(RustStandardsError):
    """The checker could not read the project."""


@dataclass(frozen=True, slots=True)
class Manifest:
    """A TOML file: its path relative to the checked root, its text and its tables."""

    path: Path
    text: str
    data: Table

    @property
    def directory(self) -> Path:
        return self.path.parent

    def line(self, needle: str) -> int:
        """The first line that mentions `needle`, or 1."""
        for number, text in enumerate(self.text.splitlines(), start=1):
            if needle in text:
                return number
        return 1

    def diagnostic(self, needle: str, rule: str, message: str) -> Diagnostic:
        return Diagnostic(self.path, self.line(needle), rule, message)


@dataclass(frozen=True, slots=True)
class Package:
    """A Cargo package: its manifest, the workspace it belongs to and its targets."""

    manifest: Manifest
    workspace: Manifest | None
    files: frozenset[Path]

    @property
    def directory(self) -> Path:
        return self.manifest.directory

    @property
    def name(self) -> str:
        return _string(_table(self.manifest.data, "package"), "name") or ""

    def library_root(self) -> Path | None:
        path = _string(_table(self.manifest.data, "lib"), "path") or "src/lib.rs"
        return self._existing(path)

    def binary_roots(self) -> list[Path]:
        roots = [self._existing("src/main.rs")]
        roots.extend(
            self._existing(_string(target, "path") or "")
            for target in _tables(self.manifest.data, "bin")
        )
        for path in self.files:
            parts = path.relative_to(self.directory).parts
            if parts[:2] == ("src", "bin") and (
                len(parts) == 3 or (len(parts) == 4 and parts[3] == "main.rs")
            ):
                roots.append(path)
        return sorted(
            {root for root in roots if root is not None and root.suffix == ".rs"}
        )

    def test_roots(self) -> list[Path]:
        roots: list[Path] = []
        for path in self.files:
            parts = path.relative_to(self.directory).parts
            if parts[:1] == ("tests",) and (
                len(parts) == 2 or (len(parts) == 3 and parts[2] == "main.rs")
            ):
                roots.append(path)
        return sorted(roots)

    @property
    def is_application(self) -> bool:
        return bool(self.binary_roots())

    def _existing(self, relative: str) -> Path | None:
        path = self.directory / relative
        return path if path in self.files else None


def _table(data: Table, key: str) -> Table:
    value = data.get(key)
    return value if isinstance(value, dict) else {}


def _tables(data: Table, key: str) -> list[Table]:
    value = data.get(key)
    if not isinstance(value, list):
        return []
    return [item for item in value if isinstance(item, dict)]


def _string(data: Table, key: str) -> str | None:
    value = data.get(key)
    return value if isinstance(value, str) else None


def read_manifest(root: Path, path: Path) -> Manifest:
    try:
        text = (root / path).read_text(encoding="utf-8")
        data = tomllib.loads(text)
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise CheckerError(f"cannot read {path}: {error}") from error
    return Manifest(path, text, data)


def read_manifests(root: Path, files: set[Path]) -> dict[Path, Manifest]:
    """Every `Cargo.toml` among `files`, by the directory that holds it."""
    return {
        path.parent: read_manifest(root, path)
        for path in sorted(files)
        if path.name == "Cargo.toml"
    }


def packages(manifests: dict[Path, Manifest], files: set[Path]) -> list[Package]:
    """Every package among `manifests`, with its workspace manifest and its files."""
    found: list[Package] = []
    for directory, manifest in manifests.items():
        if "package" not in manifest.data:
            continue
        workspace = next(
            (
                manifests[parent]
                for parent in (directory, *directory.parents)
                if parent in manifests and "workspace" in manifests[parent].data
            ),
            None,
        )
        owned = frozenset(
            path
            for path in files
            if path.is_relative_to(directory) and _owner(path, manifests) == directory
        )
        found.append(Package(manifest, workspace, owned))
    return found


def _owner(path: Path, manifests: dict[Path, Manifest]) -> Path | None:
    return next(
        (
            parent
            for parent in path.parents
            if parent in manifests and "package" in manifests[parent].data
        ),
        None,
    )


def _inherited(package: Package, section: str, key: str) -> object:
    """A `[package]` value, following `key.workspace = true` to the workspace."""
    value = _table(package.manifest.data, section).get(key)
    if isinstance(value, dict) and value.get("workspace") is True:
        if package.workspace is None:
            return None
        workspace = _table(package.workspace.data, "workspace")
        return _table(workspace, section).get(key)
    return value


def _lints(package: Package) -> Table:
    lints = _table(package.manifest.data, "lints")
    if lints.get("workspace") is True and package.workspace is not None:
        return _table(_table(package.workspace.data, "workspace"), "lints")
    return lints


def _level(lints: Table, tool: str, lint: str) -> tuple[str | None, int]:
    value = _table(lints, tool).get(lint)
    if isinstance(value, str):
        return value, 0
    if isinstance(value, dict):
        level = value.get("level")
        priority = value.get("priority", 0)
        return (
            level if isinstance(level, str) else None,
            priority if isinstance(priority, int) else 0,
        )
    return None, 0


def _at_least(level: str | None, minimum: str) -> bool:
    return level in _LEVELS and _LEVELS.index(level) >= _LEVELS.index(minimum)


def _required_lints(*, library: bool) -> Iterator[tuple[str, str, str]]:
    yield "rust", "unsafe_code", "forbid"
    yield "rust", "unreachable_pub", "warn"
    if library:
        yield "rust", "missing_docs", "warn"
    yield "clippy", "unwrap_used", "deny"
    yield "clippy", "mod_module_files", "warn"
    yield "clippy", "module_name_repetitions", "warn"


def _lint_diagnostics(package: Package, *, library: bool) -> list[Diagnostic]:
    manifest = package.manifest
    lints = _lints(package)
    found: list[Diagnostic] = []
    for group in ("all", "pedantic"):
        level, priority = _level(lints, "clippy", group)
        if not _at_least(level, "warn") or priority >= 0:
            found.append(
                manifest.diagnostic(
                    "[lints",
                    "RS104",
                    f'set clippy {group} = {{ level = "warn", priority = -1 }}',
                )
            )
    for tool, lint, minimum in _required_lints(library=library):
        level, _ = _level(lints, tool, lint)
        if not _at_least(level, minimum):
            found.append(
                manifest.diagnostic(
                    "[lints", "RS104", f'set {tool} {lint} = "{minimum}" or stricter'
                )
            )
    return found


def _nearest(root: Path, package: Package, names: tuple[str, ...]) -> Path | None:
    for directory in (package.directory, *package.directory.parents):
        for name in names:
            if (root / directory / name).is_file():
                return directory / name
    return None


def _toolchain_diagnostics(
    root: Path, package: Package, *, application: bool
) -> list[Diagnostic]:
    manifest = package.manifest
    rust_version = _inherited(package, "package", "rust-version")
    found: list[Diagnostic] = []
    minor = _MINOR.fullmatch(rust_version) if isinstance(rust_version, str) else None
    if minor is None:
        found.append(
            manifest.diagnostic(
                "rust-version",
                "RS102",
                'set rust-version to the minor the package targets, such as "1.95"',
            )
        )
    path = _nearest(root, package, ("rust-toolchain.toml",))
    if path is None:
        found.append(
            Diagnostic(
                manifest.path, 1, "RS103", "add a rust-toolchain.toml beside Cargo.toml"
            )
        )
        return found
    toolchain = read_manifest(root, path)
    settings = _table(toolchain.data, "toolchain")
    channel = _string(settings, "channel") or ""
    exact = _EXACT.fullmatch(channel)
    if application and exact is None:
        found.append(
            toolchain.diagnostic(
                "channel",
                "RS103",
                "pin an application's channel to an exact X.Y.Z release",
            )
        )
    if not application and channel != "stable":
        found.append(
            toolchain.diagnostic(
                "channel", "RS103", 'track channel = "stable" in a library'
            )
        )
    if (
        application
        and exact is not None
        and minor is not None
        and exact.groups() != minor.groups()
    ):
        found.append(
            manifest.diagnostic(
                "rust-version",
                "RS102",
                f'set rust-version to "{exact[1]}.{exact[2]}", the channel\'s minor',
            )
        )
    components = settings.get("components")
    if not isinstance(components, list) or not {"clippy", "rustfmt"} <= set(components):
        found.append(
            toolchain.diagnostic(
                "components", "RS103", 'install components = ["clippy", "rustfmt"]'
            )
        )
    if settings.get("profile") != "minimal":
        found.append(
            toolchain.diagnostic("profile", "RS103", 'set profile = "minimal"')
        )
    return found


def _clippy_diagnostics(root: Path, package: Package) -> list[Diagnostic]:
    path = _nearest(root, package, ("clippy.toml", ".clippy.toml"))
    if (
        path is not None
        and read_manifest(root, path).data.get("allow-unwrap-in-tests") is True
    ):
        return []
    return [
        Diagnostic(
            path or package.manifest.path,
            1,
            "RS105",
            "set allow-unwrap-in-tests = true in clippy.toml",
        )
    ]


def _dependency_tables(data: Table) -> Iterator[Table]:
    for name in _DEPENDENCY_TABLES:
        yield _table(data, name)
    for target in _table(data, "target").values():
        if isinstance(target, dict):
            for name in _DEPENDENCY_TABLES:
                yield _table(target, name)
    yield _table(_table(data, "workspace"), "dependencies")


def dependency_diagnostics(manifest: Manifest) -> list[Diagnostic]:
    """Git dependencies must be pinned to a full commit."""
    found: list[Diagnostic] = []
    for table in _dependency_tables(manifest.data):
        for name, spec in table.items():
            if not isinstance(spec, dict) or "git" not in spec:
                continue
            rev = spec.get("rev")
            if not isinstance(rev, str) or not _COMMIT.fullmatch(rev):
                found.append(
                    manifest.diagnostic(
                        str(spec["git"]),
                        "RS106",
                        f"pin git dependency {name} to a full commit with rev",
                    )
                )
    return found


def package_diagnostics(
    root: Path, package: Package, *, application_workspace: bool
) -> list[Diagnostic]:
    """Manifest, toolchain and lint configuration rules for one package."""
    manifest = package.manifest
    library = not package.is_application
    found: list[Diagnostic] = []
    if _inherited(package, "package", "edition") != "2024":
        found.append(manifest.diagnostic("edition", "RS101", 'set edition = "2024"'))
    found.extend(
        _toolchain_diagnostics(root, package, application=application_workspace)
    )
    found.extend(_lint_diagnostics(package, library=library))
    found.extend(_clippy_diagnostics(root, package))
    if library and "anyhow" in _table(manifest.data, "dependencies"):
        found.append(
            manifest.diagnostic(
                "anyhow", "RS003", "a library returns its own errors; drop anyhow"
            )
        )
    workspace = package.workspace
    if workspace is not None and workspace.directory != package.directory:
        expected = workspace.directory / "crates" / package.name
        if package.directory != expected:
            found.append(
                Diagnostic(
                    manifest.path,
                    1,
                    "RS107",
                    f"place workspace crate {package.name} at {expected.as_posix()}",
                )
            )
    return found
