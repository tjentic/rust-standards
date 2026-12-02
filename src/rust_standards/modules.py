"""Follow each crate's `mod` declarations to the files that hold its modules."""

from dataclasses import dataclass
from enum import StrEnum
from pathlib import Path

from tree_sitter import Node, Tree

from rust_standards import syntax
from rust_standards.manifests import CheckerError, Package


class Crate(StrEnum):
    """The kind of crate a source file is compiled into."""

    LIBRARY = "library"
    BINARY = "binary"
    TEST = "test"


@dataclass(frozen=True, slots=True)
class SourceFile:
    """A Rust file in a crate's module tree, parsed."""

    path: Path
    package: Package
    crate: Crate
    module: tuple[str, ...]
    test_only: bool
    tree: Tree

    @property
    def is_crate_root(self) -> bool:
        return not self.module


def _parse(root: Path, path: Path) -> Tree:
    try:
        return syntax.parse((root / path).read_bytes())
    except OSError as error:
        raise CheckerError(f"cannot read {path}: {error}") from error


def _inline_modules(declaration: Node) -> list[str]:
    names: list[str] = []
    current = declaration.parent
    while current is not None:
        if current.type == "mod_item":
            names.append(syntax.text(current.child_by_field_name("name")))
        current = current.parent
    names.reverse()
    return names


def _path_attribute(declaration: Node) -> str | None:
    for attribute in syntax.attributes(declaration):
        if syntax.attribute_name(attribute) == "path":
            value = attribute.child_by_field_name("value")
            if value is not None:
                return syntax.text(value).strip('"')
    return None


def _module_file(package: Package, parent: Path, declaration: Node) -> Path | None:
    name = syntax.text(declaration.child_by_field_name("name"))
    owns_directory = parent.name == "mod.rs" or parent in _crate_roots(package)
    directory = parent.parent if owns_directory else parent.parent / parent.stem
    directory = directory.joinpath(*_inline_modules(declaration))
    explicit = _path_attribute(declaration)
    if explicit is not None:
        candidates = [parent.parent / explicit]
    else:
        candidates = [directory / f"{name}.rs", directory / name / "mod.rs"]
    return next((path for path in candidates if path in package.files), None)


def _crate_roots(package: Package) -> set[Path]:
    roots = {*package.binary_roots(), *package.test_roots()}
    library = package.library_root()
    if library is not None:
        roots.add(library)
    return roots


def source_files(root: Path, package: Package) -> list[SourceFile]:
    """Every file reachable from the package's library, binaries and tests."""
    starts: list[tuple[Path, Crate]] = []
    library = package.library_root()
    if library is not None:
        starts.append((library, Crate.LIBRARY))
    starts.extend((path, Crate.BINARY) for path in package.binary_roots())
    starts.extend((path, Crate.TEST) for path in package.test_roots())

    found: list[SourceFile] = []
    for start, crate in starts:
        pending: list[tuple[Path, tuple[str, ...], bool]] = [
            (start, (), crate is Crate.TEST)
        ]
        seen: set[Path] = set()
        while pending:
            path, module, test_only = pending.pop()
            if path in seen:
                continue
            seen.add(path)
            tree = _parse(root, path)
            found.append(SourceFile(path, package, crate, module, test_only, tree))
            for node in syntax.walk(tree.root_node):
                if (
                    node.type != "mod_item"
                    or node.child_by_field_name("body") is not None
                ):
                    continue
                child = _module_file(package, path, node)
                if child is None:
                    continue
                name = syntax.text(node.child_by_field_name("name"))
                pending.append(
                    (
                        child,
                        (*module, *_inline_modules(node), name),
                        test_only or syntax.in_test(node),
                    )
                )
    return found
