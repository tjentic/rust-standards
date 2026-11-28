"""Create a new Rust application or library with the selected conventions."""

import argparse
import re
import subprocess
from importlib.resources import files
from pathlib import Path

from repo_standards import starter_files

from rust_standards.errors import RustStandardsError

_NAME = re.compile(r"^[a-z][a-z0-9]*(?:[-_][a-z0-9]+)*$")
_VERSION = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
_PLACEHOLDER = re.compile(r"__[A-Z_]+__")
_RESERVED = {
    "abstract",
    "alloc",
    "as",
    "async",
    "await",
    "become",
    "box",
    "break",
    "const",
    "continue",
    "core",
    "crate",
    "do",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "macro",
    "match",
    "mod",
    "move",
    "mut",
    "override",
    "priv",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "std",
    "struct",
    "super",
    "test",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
    "aux",
    "con",
    "nul",
    "prn",
    *(f"com{index}" for index in range(1, 10)),
    *(f"lpt{index}" for index in range(1, 10)),
}
_FILES = {
    "Cargo.toml.in": "Cargo.toml",
    "rust-toolchain.toml.in": "rust-toolchain.toml",
    "rustfmt.toml.in": "rustfmt.toml",
    "clippy.toml.in": "clippy.toml",
    "gitattributes.in": ".gitattributes",
    "gitignore.in": ".gitignore",
    "ci.yml.in": ".github/workflows/ci.yml",
    "AGENTS.md.in": "AGENTS.md",
    "CLAUDE.md.in": "CLAUDE.md",
    "lib.rs.in": "src/lib.rs",
    "main.rs.in": "src/main.rs",
}


def _installed_stable() -> str:
    try:
        result = subprocess.run(
            ["rustc", "+stable", "--version"],
            capture_output=True,
            text=True,
            check=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        msg = "cannot read the stable Rust toolchain; set --toolchain or install rustup"
        raise RustStandardsError(msg) from error
    version = re.match(r"rustc (\d+\.\d+\.\d+)", result.stdout)
    if version is None:
        msg = f"unrecognised rustc version: {result.stdout.strip()}"
        raise RustStandardsError(msg)
    return version[1]


def _render(template: str, values: dict[str, str], *, library: bool) -> str:
    lines: list[str] = []
    for line in template.splitlines():
        if line.startswith("__LIB__"):
            if not library:
                continue
            line = line.removeprefix("__LIB__")
        elif line.startswith("__BIN__"):
            if library:
                continue
            line = line.removeprefix("__BIN__")

        if "__DESCRIPTION__" in line and not values["__DESCRIPTION__"]:
            continue
        lines.append(_PLACEHOLDER.sub(lambda match: values[match[0]], line))
    return re.sub(r"\n{3,}", "\n\n", "\n".join(lines) + "\n")


def _plan(
    name: str, description: str, toolchain: str, *, library: bool
) -> dict[str, str]:
    if not _NAME.fullmatch(name) or name in _RESERVED:
        msg = f"invalid Rust project name: {name}"
        raise RustStandardsError(msg)
    version = _VERSION.fullmatch(toolchain)
    if version is None or (int(version[1]), int(version[2])) < (1, 85):
        msg = "toolchain must be an exact Rust version at or above 1.85.0"
        raise RustStandardsError(msg)
    if library and not description.strip():
        msg = "a library needs --description for its crate documentation"
        raise RustStandardsError(msg)
    if any(character in description for character in ('"', "\\", "\n", "\r")):
        msg = "description must be one line without quotes or backslashes"
        raise RustStandardsError(msg)

    values = {
        "__NAME__": name,
        "__KIND__": "library" if library else "application",
        "__DESCRIPTION__": description,
        "__CHANNEL__": "stable" if library else toolchain,
        "__RUST_VERSION__": f"{version[1]}.{version[2]}",
    }
    templates = files("rust_standards").joinpath("templates")
    return {
        destination: _render(
            templates.joinpath(source).read_text(encoding="utf-8"),
            values,
            library=library,
        )
        for source, destination in _FILES.items()
        if not library or source != "main.rs.in"
    }


def main(argv: list[str] | None = None) -> int:
    """Create a Rust project and return a terminal status."""
    parser = argparse.ArgumentParser(
        description="Create a package with the Rust standards."
    )
    parser.add_argument("--name", required=True, help="lowercase Rust package name")
    parser.add_argument(
        "--destination", required=True, type=Path, help="existing parent directory"
    )
    parser.add_argument("--lib", action="store_true", help="create a library")
    parser.add_argument("--description", default="", help="one-line crate description")
    parser.add_argument(
        "--toolchain", help="exact Rust version, defaulting to installed stable"
    )
    parser.add_argument(
        "--dry-run", action="store_true", help="list files without creating them"
    )
    parser.add_argument(
        "--catalog",
        type=Path,
        help="use this standards catalog for setup and generated CI",
    )
    parser.add_argument(
        "--select",
        action="append",
        default=[],
        help="additional catalog entry to enable",
    )
    args = parser.parse_args(argv)

    try:
        if not args.destination.is_dir():
            msg = f"destination is not a directory: {args.destination}"
            raise RustStandardsError(msg)
        project = args.destination / args.name
        if project.exists() or project.is_symlink():
            msg = f"project already exists: {project}"
            raise RustStandardsError(msg)
        planned = _plan(
            args.name,
            args.description,
            args.toolchain or _installed_stable(),
            library=args.lib,
        )
        planned.update(
            starter_files(planned, catalog=args.catalog, selected=args.select)
        )
        if args.dry_run:
            for relative in planned:
                print(project / relative)
            return 0
        project.mkdir()
        for relative, contents in planned.items():
            path = project / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(contents, encoding="utf-8", newline="\n")
    except (RustStandardsError, ValueError, TypeError, OSError) as error:
        parser.exit(1, f"error: {error}\n")
    print(f"created {project}")
    return 0
