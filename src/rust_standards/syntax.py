"""Read Rust syntax trees: attributes, test scopes and the paths a file names."""

from collections.abc import Iterator

import tree_sitter_rust
from tree_sitter import Language, Node, Parser, Tree

_PARSER = Parser(Language(tree_sitter_rust.language()))
_TRIVIA = {"line_comment", "block_comment"}


def parse(source: bytes) -> Tree:
    return _PARSER.parse(source)


def text(node: Node | None) -> str:
    if node is None or node.text is None:
        return ""
    return node.text.decode(errors="replace")


def line(node: Node) -> int:
    return node.start_point.row + 1


def walk(node: Node) -> Iterator[Node]:
    """`node` and every node beneath it, in source order."""
    pending = [node]
    while pending:
        current = pending.pop()
        yield current
        pending.extend(reversed(current.children))


def attributes(item: Node) -> list[Node]:
    """The outer attributes written before `item`, nearest last.

    easy-ext's `pub(crate) impl` is not Rust grammar, so the visibility parses as an
    error node between the attributes and the impl; it is skipped.
    """
    found: list[Node] = []
    sibling = item.prev_sibling
    while sibling is not None:
        if sibling.type == "attribute_item":
            attribute = sibling.named_child(0)
            if attribute is not None:
                found.append(attribute)
        elif not (
            sibling.type in _TRIVIA
            or (sibling.type == "ERROR" and _is_visibility(sibling))
        ):
            break
        sibling = sibling.prev_sibling
    found.reverse()
    return found


def _is_visibility(node: Node) -> bool:
    return [child.type for child in node.named_children] == ["visibility_modifier"]


def attribute_name(attribute: Node) -> str:
    """The attribute's path without its arguments, such as `cfg` or `easy_ext::ext`."""
    names = [
        text(child) for child in attribute.named_children if child.type != "token_tree"
    ]
    return "".join(names) if len(names) == 1 else text(attribute).split("(", 1)[0]


def arguments(attribute: Node) -> Node | None:
    return next(
        (child for child in attribute.named_children if child.type == "token_tree"),
        None,
    )


def tokens(tree: Node | None) -> list[str]:
    """The identifiers inside an attribute's or macro's token tree."""
    if tree is None:
        return []
    return [text(node) for node in walk(tree) if node.type == "identifier"]


def derives(item: Node) -> set[str]:
    """The last path segment of each trait `item` derives."""
    derived: set[str] = set()
    for attribute in attributes(item):
        if attribute_name(attribute) == "derive":
            tree = arguments(attribute)
            if tree is not None:
                derived.update(_last_segments(text(tree).strip("()")))
    return derived


def _last_segments(listing: str) -> Iterator[str]:
    for path in listing.split(","):
        name = path.strip().rsplit("::", 1)[-1]
        if name:
            yield name


def is_test_attribute(attribute: Node) -> bool:
    name = attribute_name(attribute)
    if name == "test" or name.endswith("::test"):
        return True
    return name == "cfg" and tokens(arguments(attribute)) == ["test"]


def in_test(node: Node) -> bool:
    """Whether `node` is inside an item compiled only for tests."""
    current: Node | None = node
    while current is not None:
        if any(is_test_attribute(attribute) for attribute in attributes(current)):
            return True
        current = current.parent
    return False


def use_paths(declaration: Node) -> Iterator[tuple[str, Node]]:
    """Each full path a `use` declaration imports, with the node that names it."""
    argument = declaration.child_by_field_name("argument")
    if argument is not None:
        yield from _use_tree("", argument)


def _use_tree(prefix: str, node: Node) -> Iterator[tuple[str, Node]]:
    join = f"{prefix}::" if prefix else ""
    match node.type:
        case "scoped_use_list":
            path = text(node.child_by_field_name("path"))
            listing = node.child_by_field_name("list")
            if listing is not None:
                yield from _use_tree(f"{join}{path}" if path else prefix, listing)
        case "use_list":
            for child in node.named_children:
                if child.type not in _TRIVIA:
                    yield from _use_tree(prefix, child)
        case "use_as_clause":
            aliased = node.child_by_field_name("path")
            if aliased is not None:
                yield from _use_tree(prefix, aliased)
        case "use_wildcard":
            yield f"{join}{text(node).removesuffix('*').removesuffix('::')}", node
        case "self":
            yield prefix, node
        case _:
            yield f"{join}{text(node)}", node


def paths(root: Node) -> Iterator[tuple[str, Node]]:
    """Every path `root` names: imports, qualified paths and macro names."""
    for node in walk(root):
        if node.type == "use_declaration":
            yield from use_paths(node)
        elif node.type in {"scoped_identifier", "scoped_type_identifier"}:
            parent = node.parent
            if parent is None or parent.type not in {
                "scoped_identifier",
                "scoped_type_identifier",
                "scoped_use_list",
                "use_as_clause",
                "use_declaration",
                "use_list",
                "use_wildcard",
            }:
                yield "".join(text(node).split()), node
