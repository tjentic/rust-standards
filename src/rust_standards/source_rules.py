"""Rules evaluated on one parsed Rust file in its crate's module tree."""

from collections.abc import Callable, Iterator
from pathlib import Path

from tree_sitter import Node

from rust_standards import syntax
from rust_standards.diagnostic import Diagnostic
from rust_standards.modules import Crate, SourceFile

type Rule = Callable[[SourceFile], Iterator[Diagnostic]]

_ERROR_TRAITS = {"Error", "std::error::Error", "core::error::Error"}
_DEREF_TRAITS = {"Deref", "DerefMut", "std::ops::Deref", "std::ops::DerefMut"}
_TRAILING_PUNCTUATION = tuple(".!?;:,")
_BUCKET_MODULES = {"shared", "common", "application", "infrastructure"}
_OWNED_FORMS = {
    "String": "str",
    "PathBuf": "Path",
    "Vec": "[T]",
    "OsString": "OsStr",
    "CString": "CStr",
}
_GETTER_EXCEPTIONS = {"get_mut", "get_unchecked", "get_unchecked_mut"}
_IO_MODULES = ("std::fs", "std::net", "std::process", "std::io", "std::env", "std::os")
_IO_CRATES = {
    "async_std",
    "atomic_write_file",
    "crossterm",
    "diesel",
    "directories",
    "dirs",
    "file_id",
    "git2",
    "gix",
    "hyper",
    "libsqlite3_sys",
    "mio",
    "mongodb",
    "notify",
    "postgres",
    "ratatui",
    "redis",
    "reqwest",
    "rusqlite",
    "sea_orm",
    "smol",
    "sqlx",
    "sysinfo",
    "tempfile",
    "termion",
    "tokio",
    "tokio_postgres",
    "ureq",
    "wait_timeout",
    "walkdir",
}
_CLOCKS = {
    "SystemTime",
    "Instant",
    "Utc",
    "Local",
    "OffsetDateTime",
    "Timestamp",
    "Zoned",
}
_PRINT_MACROS = {"print", "println", "eprint", "eprintln", "dbg"}


def _at(source: SourceFile, node: Node, rule: str, message: str) -> Diagnostic:
    return Diagnostic(source.path, syntax.line(node), rule, message)


def _nodes(source: SourceFile, *types: str) -> Iterator[Node]:
    wanted = set(types)
    return (node for node in syntax.walk(source.tree.root_node) if node.type in wanted)


def _name(node: Node) -> str:
    return syntax.text(node.child_by_field_name("name"))


def _trait(impl: Node) -> str:
    return "".join(syntax.text(impl.child_by_field_name("trait")).split())


def re_exports(source: SourceFile) -> Iterator[Diagnostic]:
    """An application re-exports nothing; a library re-exports only at its root."""
    if source.crate is Crate.TEST:
        return
    for node in _nodes(source, "use_declaration"):
        visibility = next(
            (child for child in node.children if child.type == "visibility_modifier"),
            None,
        )
        if visibility is None:
            continue
        if source.package.is_application:
            yield _at(
                source,
                node,
                "RS001",
                "an application re-exports nothing; import the item by its own path",
            )
        elif syntax.text(visibility) == "pub" and not source.is_crate_root:
            yield _at(
                source,
                node,
                "RS001",
                "re-export a library's API only at the crate root",
            )


def thin_main(source: SourceFile) -> Iterator[Diagnostic]:
    """A binary's root holds only imports, module declarations and `main`."""
    if source.crate is not Crate.BINARY or not source.is_crate_root:
        return
    for item in source.tree.root_node.named_children:
        if item.type in {
            "use_declaration",
            "attribute_item",
            "inner_attribute_item",
            "line_comment",
            "block_comment",
            "extern_crate_declaration",
        }:
            continue
        if item.type == "mod_item" and item.child_by_field_name("body") is None:
            continue
        if item.type == "function_item" and _name(item) == "main":
            continue
        if item.type == "ERROR" and not item.named_children:
            continue
        yield _at(
            source, item, "RS002", "keep main.rs thin; move this into the library"
        )


def anyhow_at_edge(source: SourceFile) -> Iterator[Diagnostic]:
    """`anyhow` stays in the binary: libraries return their own errors."""
    if source.crate is not Crate.LIBRARY:
        return
    lines: set[int] = set()
    for node in _nodes(source, "identifier"):
        if syntax.text(node) == "anyhow" and syntax.line(node) not in lines:
            lines.add(syntax.line(node))
            yield _at(
                source, node, "RS003", "use anyhow only at the binary's top level"
            )


def thiserror_types(source: SourceFile) -> Iterator[Diagnostic]:
    """Each error type derives `thiserror::Error` with a message in house style."""
    for node in _nodes(source, "struct_item", "enum_item", "impl_item", "attribute"):
        if node.type in {"struct_item", "enum_item"}:
            if _name(node).endswith("Error") and "Error" not in syntax.derives(node):
                yield _at(
                    source, node, "RS004", f"derive thiserror::Error for {_name(node)}"
                )
        elif node.type == "impl_item":
            if _trait(node) in _ERROR_TRAITS:
                yield _at(
                    source,
                    node,
                    "RS004",
                    "derive thiserror::Error instead of implementing Error by hand",
                )
        elif syntax.attribute_name(node) == "error":
            message = next(
                (item for item in syntax.walk(node) if item.type == "string_content"),
                None,
            )
            if message is not None and syntax.text(message).endswith(
                _TRAILING_PUNCTUATION
            ):
                yield _at(
                    source, node, "RS005", "end an error message without punctuation"
                )


def sendable_errors(source: SourceFile) -> Iterator[Diagnostic]:
    """A boxed error is `Send + Sync`, so the error holding it is too."""
    for node in _nodes(source, "dynamic_type"):
        trait = "".join(syntax.text(node.child_by_field_name("trait")).split())
        if trait not in _ERROR_TRAITS:
            continue
        bounds: set[str] = set()
        parent = node.parent
        while parent is not None and parent.type == "bounded_type":
            bounds.update(
                "".join(syntax.text(child).split())
                for child in parent.named_children
                if child.type != "bounded_type"
            )
            parent = parent.parent
        if not {"Send", "Sync"} <= {bound.rsplit("::", 1)[-1] for bound in bounds}:
            yield _at(source, node, "RS006", "box errors as dyn Error + Send + Sync")


def _path_breach(path: str) -> str | None:
    segments = path.split("::")
    if segments[0] == "crate" and len(segments) > 1 and segments[1] != "domain":
        return f"the domain imports no adapter module ({'::'.join(segments[:2])})"
    if path.startswith(_IO_MODULES) or segments[0] in _IO_CRATES:
        return f"the domain does no I/O ({path})"
    if segments[0].startswith("serde"):
        return "domain types derive no serde traits; convert at the adapter"
    if (
        len(segments) >= 2
        and segments[-1] in {"now", "now_utc", "now_local"}
        and segments[-2] in _CLOCKS
    ):
        return "read the clock at the entry point and pass the time in"
    if segments[-1] in {"Rc", "RefCell"}:
        return "hold other aggregates by ID, not through Rc or RefCell"
    return None


def _node_breach(node: Node) -> str | None:
    match node.type:
        case "macro_invocation":
            name = syntax.text(node.child_by_field_name("macro"))
            if name in _PRINT_MACROS:
                return f"the domain does no I/O ({name}!)"
        case "type_identifier" if syntax.text(node) in {"Rc", "RefCell"}:
            return "hold other aggregates by ID, not through Rc or RefCell"
        case "impl_item" if _trait(node) in _DEREF_TRAITS:
            return "read a value's inner value through a getter, not Deref"
        case "struct_item" | "enum_item" if syntax.derives(node) & {
            "Serialize",
            "Deserialize",
        }:
            return "domain types derive no serde traits; convert at the adapter"
    return None


def pure_domain(source: SourceFile) -> Iterator[Diagnostic]:
    """The `domain` module does no I/O and depends on no adapter."""
    if source.module[:1] != ("domain",) or source.test_only:
        return
    root = source.tree.root_node
    breaches = [(_path_breach(path), node) for path, node in syntax.paths(root)]
    breaches.extend((_node_breach(node), node) for node in syntax.walk(root))
    for breach, node in breaches:
        if breach is not None and not syntax.in_test(node):
            yield _at(source, node, "RS007", breach)


def module_names(source: SourceFile) -> Iterator[Diagnostic]:
    """Modules are named for their concept, never as a bucket or a layer."""
    for node in _nodes(source, "mod_item"):
        if _name(node) in _BUCKET_MODULES:
            yield _at(
                source,
                node,
                "RS008",
                f"name module {_name(node)} for the concept it holds",
            )


def unit_tests(source: SourceFile) -> Iterator[Diagnostic]:
    """Unit tests are one `#[cfg(test)] mod tests` at the bottom of the file."""
    if source.crate is Crate.TEST:
        return
    items = [
        item
        for item in source.tree.root_node.named_children
        if item.type not in {"attribute_item", "line_comment", "block_comment", "ERROR"}
    ]
    for index, item in enumerate(items):
        if item.type != "mod_item" or not any(
            syntax.is_test_attribute(attribute) for attribute in syntax.attributes(item)
        ):
            continue
        if _name(item) != "tests" or item.child_by_field_name("body") is None:
            yield _at(
                source,
                item,
                "RS009",
                "write unit tests in a #[cfg(test)] mod tests in the file they test",
            )
        elif index != len(items) - 1:
            yield _at(source, item, "RS009", "put mod tests at the bottom of the file")


def _type_names(node: Node | None) -> set[str]:
    if node is None:
        return set()
    names = {
        syntax.text(item)
        for item in syntax.walk(node)
        if item.type in {"type_identifier", "primitive_type"}
    }
    if node.type in {"array_type", "slice_type"} or syntax.text(node).startswith("["):
        names.add("Slice")
    return {name[:1].upper() + name[1:] for name in names}


def _outer_type(node: Node | None) -> str:
    if node is None:
        return ""
    if node.type == "generic_type":
        node = node.child_by_field_name("type")
    return syntax.text(node).rsplit("::", 1)[-1]


def extension_traits(source: SourceFile) -> Iterator[Diagnostic]:
    """An `#[ext]` block is named `<Type>Ext`, extends a borrowed type, takes &self."""
    for impl in _nodes(source, "impl_item"):
        ext = next(
            (
                attribute
                for attribute in syntax.attributes(impl)
                if syntax.attribute_name(attribute) in {"ext", "easy_ext::ext"}
            ),
            None,
        )
        if ext is None:
            continue
        extended = impl.child_by_field_name("type")
        names = syntax.tokens(syntax.arguments(ext))
        expected = sorted(f"{name}Ext" for name in _type_names(extended))
        suggested = expected[0] if expected else "TypeExt"
        if not names:
            yield _at(
                source,
                ext,
                "RS010",
                f"name the extension trait, such as #[ext({suggested})]",
            )
        elif names[0] not in expected:
            yield _at(
                source,
                ext,
                "RS010",
                f"name the extension trait for its type: {' or '.join(expected)}",
            )
        owned = _outer_type(extended)
        if owned in _OWNED_FORMS:
            yield _at(
                source,
                impl,
                "RS010",
                f"extend the borrowed form {_OWNED_FORMS[owned]}, not {owned}",
            )
        body = impl.child_by_field_name("body")
        for method in body.named_children if body is not None else []:
            if method.type != "function_item":
                continue
            parameters = method.child_by_field_name("parameters")
            first = parameters.named_child(0) if parameters is not None else None
            receiver = (
                syntax.text(first)
                if first is not None and first.type == "self_parameter"
                else ""
            )
            if (
                not receiver.startswith("&")
                or "mut" in receiver.replace("&", " ").split()
            ):
                yield _at(
                    source,
                    method,
                    "RS010",
                    f"extension method {_name(method)} takes &self",
                )


def reasoned_panics(source: SourceFile) -> Iterator[Diagnostic]:
    """A panic says why the state cannot occur."""
    for node in _nodes(source, "macro_invocation"):
        name = syntax.text(node.child_by_field_name("macro"))
        if name not in {"unreachable", "panic"}:
            continue
        arguments = next(
            (child for child in node.named_children if child.type == "token_tree"), None
        )
        if arguments is None or not arguments.named_children:
            yield _at(
                source, node, "RS011", f'say why the state cannot occur: {name}!("...")'
            )


def getter_names(source: SourceFile) -> Iterator[Diagnostic]:
    """A getter takes no `get_` prefix."""
    for impl in _nodes(source, "impl_item"):
        if impl.child_by_field_name("trait") is not None:
            continue
        body = impl.child_by_field_name("body")
        for method in body.named_children if body is not None else []:
            name = _name(method)
            if (
                method.type != "function_item"
                or not name.startswith("get_")
                or name in _GETTER_EXCEPTIONS
            ):
                continue
            parameters = method.child_by_field_name("parameters")
            listed = (
                [item.type for item in parameters.named_children]
                if parameters is not None
                else []
            )
            if listed == ["self_parameter"]:
                yield _at(
                    source,
                    method,
                    "RS012",
                    f"name the getter {name.removeprefix('get_')}, without get_",
                )


RULES: tuple[Rule, ...] = (
    re_exports,
    thin_main,
    anyhow_at_edge,
    thiserror_types,
    sendable_errors,
    pure_domain,
    module_names,
    unit_tests,
    extension_traits,
    reasoned_panics,
    getter_names,
)


def integration_layout(
    package_files: frozenset[Path], directory: Path
) -> Iterator[Diagnostic]:
    """Integration tests are one binary, `tests/it/main.rs`."""
    for path in sorted(package_files):
        parts = path.relative_to(directory).parts
        if parts[:1] != ("tests",) or path.suffix != ".rs":
            continue
        if len(parts) == 2 or (
            len(parts) == 3 and parts[2] == "main.rs" and parts[1] != "it"
        ):
            yield Diagnostic(
                path,
                1,
                "RS009",
                "make integration tests modules of the one binary tests/it/main.rs",
            )
