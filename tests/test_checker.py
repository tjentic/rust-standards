from pathlib import Path

import pytest

from rust_standards import checker

MANIFEST = """\
[package]
name = "demo"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"

[dependencies]
anyhow = "1"

[lints.rust]
unsafe_code = "forbid"
unreachable_pub = "warn"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
unwrap_used = "deny"
mod_module_files = "warn"
module_name_repetitions = "warn"
"""

TOOLCHAIN = """\
[toolchain]
channel = "1.95.0"
components = ["clippy", "rustfmt"]
profile = "minimal"
"""

LIBRARY = """\
pub mod domain;
mod sqlite;
"""

MAIN = """\
use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::SUCCESS
}
"""

DOMAIN = """\
pub mod card;
"""

CARD = """\
#[derive(Debug, thiserror::Error)]
pub enum FinishError {
    #[error("card {0} is already done")]
    AlreadyDone(u64),
    #[error("card store unavailable")]
    Unavailable(#[source] Box<dyn std::error::Error + Send + Sync>),
}

pub struct Card {
    id: u64,
}

impl Card {
    pub fn id(&self) -> u64 {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_file() {
        let _ = std::fs::read("fixture");
        unreachable!("tests may do I/O");
    }
}
"""

SQLITE = """\
use easy_ext::ext;
use std::path::Path;

#[ext(PathExt)]
pub(crate) impl Path {
    fn stamp(&self) -> String {
        String::new()
    }
}
"""

INTEGRATION = """\
mod cards;
"""


def write(root: Path, files: dict[str, str]) -> None:
    for name, content in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


def application(root: Path) -> Path:
    """A small application that meets every checked rule."""
    write(
        root,
        {
            "Cargo.toml": MANIFEST,
            "rust-toolchain.toml": TOOLCHAIN,
            "clippy.toml": "allow-unwrap-in-tests = true\n",
            "src/lib.rs": LIBRARY,
            "src/main.rs": MAIN,
            "src/domain.rs": DOMAIN,
            "src/domain/card.rs": CARD,
            "src/sqlite.rs": SQLITE,
            "tests/it/main.rs": INTEGRATION,
            "tests/it/cards.rs": "#[test]\nfn finishes() {}\n",
        },
    )
    return root


def findings(root: Path) -> list[str]:
    return [
        f"{item.path.as_posix()}:{item.line}: {item.rule}"
        for item in checker.check(root)
    ]


def rules(root: Path) -> set[str]:
    return {item.rule for item in checker.check(root)}


def test_a_conforming_application_passes(tmp_path: Path) -> None:
    assert findings(application(tmp_path)) == []


def test_main_reports_each_finding_and_fails(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    root = application(tmp_path)
    write(root, {"src/lib.rs": LIBRARY + "pub use uuid::Uuid;\n"})

    assert checker.main(["--root", str(root)]) == 1
    assert capsys.readouterr().out == (
        "src/lib.rs:3: RS001 an application re-exports nothing; "
        "import the item by its own path\n"
    )


def test_main_rejects_a_missing_root(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert checker.main(["--root", str(tmp_path / "absent")]) == 2
    assert "root is not a directory" in capsys.readouterr().err


def test_an_application_re_exports_nothing(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(root, {"src/sqlite.rs": SQLITE + "pub(crate) use std::path::PathBuf;\n"})

    assert findings(root) == ["src/sqlite.rs:10: RS001"]


def test_a_library_re_exports_only_at_its_root(tmp_path: Path) -> None:
    root = application(tmp_path)
    (root / "src/main.rs").unlink()
    write(
        root,
        {
            "Cargo.toml": MANIFEST.replace('anyhow = "1"\n', "").replace(
                'unreachable_pub = "warn"\n',
                'unreachable_pub = "warn"\nmissing_docs = "warn"\n',
            ),
            "rust-toolchain.toml": TOOLCHAIN.replace('"1.95.0"', '"stable"'),
            "src/lib.rs": LIBRARY + "pub use domain::card::Card;\n",
            "src/domain.rs": DOMAIN + "pub use card::Card;\n",
        },
    )

    assert findings(root) == ["src/domain.rs:2: RS001"]


def test_main_holds_only_imports_modules_and_main(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/main.rs": "mod cli;\n"
            + MAIN
            + "fn helper() {}\n\n#[cfg(test)]\nmod tests {}\n",
            "src/cli.rs": "pub(crate) fn run() {}\n",
        },
    )

    assert findings(root) == ["src/main.rs:7: RS002", "src/main.rs:10: RS002"]


def test_anyhow_stays_out_of_the_library(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": SQLITE
            + "pub(crate) fn open() -> anyhow::Result<()> { Ok(()) }\n",
            "src/main.rs": "use anyhow::Context;\n" + MAIN,
        },
    )

    assert findings(root) == ["src/sqlite.rs:10: RS003"]


def test_a_library_package_takes_no_anyhow(tmp_path: Path) -> None:
    root = application(tmp_path)
    (root / "src/main.rs").unlink()
    write(root, {"rust-toolchain.toml": TOOLCHAIN.replace('"1.95.0"', '"stable"')})

    assert {"RS003", "RS104"} == rules(root)


def test_error_types_derive_thiserror(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": SQLITE
            + "#[derive(Debug)]\npub(crate) struct OpenError;\n"
            + "impl std::error::Error for OpenError {}\n"
            + '#[derive(Debug, thiserror::Error)]\n#[error("Cannot read the row.")]\n'
            + "pub(crate) struct ReadError(#[source] Box<dyn std::error::Error>);\n",
        },
    )

    assert findings(root) == [
        "src/sqlite.rs:11: RS004",
        "src/sqlite.rs:12: RS004",
        "src/sqlite.rs:14: RS005",
        "src/sqlite.rs:15: RS006",
    ]


@pytest.mark.parametrize(
    ("line", "expected"),
    [
        ("use crate::sqlite::PathExt;", "RS007"),
        ("use std::{fs, path::Path};", "RS007"),
        ("fn now() { let _ = chrono::Utc::now(); }", "RS007"),
        ('fn say() { println!("hi"); }', "RS007"),
        ("struct Board { cards: std::rc::Rc<Vec<u8>> }", "RS007"),
        ("#[derive(serde::Serialize)]\nstruct Title(String);", "RS007"),
        (
            "struct Title(String);\nimpl std::ops::Deref for Title {}",
            "RS007",
        ),
        ("use crate::domain::card::Card;", None),
    ],
)
def test_the_domain_does_no_io(tmp_path: Path, line: str, expected: str | None) -> None:
    root = application(tmp_path)
    write(root, {"src/domain.rs": DOMAIN + line + "\n"})

    assert rules(root) == ({expected} if expected else set())


def test_a_domain_test_module_may_do_io(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/domain.rs": DOMAIN + "#[cfg(test)]\nmod fixtures;\n",
            "src/domain/fixtures.rs": 'fn load() { let _ = std::fs::read("x"); }\n',
        },
    )

    assert rules(root) == {"RS009"}


def test_modules_are_named_for_their_concept(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(root, {"src/lib.rs": LIBRARY + "mod common;\n", "src/common.rs": ""})

    assert findings(root) == ["src/lib.rs:3: RS008"]


def test_unit_tests_sit_at_the_bottom_in_mod_tests(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": "#[cfg(test)]\nmod tests {}\n\nfn later() {}\n",
            "src/domain.rs": DOMAIN + "#[cfg(test)]\nmod checks {}\n",
        },
    )

    assert findings(root) == ["src/domain.rs:3: RS009", "src/sqlite.rs:2: RS009"]


def test_integration_tests_form_one_binary(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(root, {"tests/cards.rs": "", "tests/board/main.rs": ""})

    assert findings(root) == ["tests/board/main.rs:1: RS009", "tests/cards.rs:1: RS009"]


@pytest.mark.parametrize(
    "block",
    [
        "#[ext]\nimpl Path {\n    fn stamp(&self) {}\n}",
        "#[ext(Stamps)]\nimpl Path {\n    fn stamp(&self) {}\n}",
        "#[ext(PathBufExt)]\nimpl PathBuf {\n    fn stamp(&self) {}\n}",
        "#[ext(PathExt)]\nimpl Path {\n    fn stamp(self) {}\n}",
        "#[ext(PathExt)]\nimpl Path {\n    fn stored(text: &str) -> Self {}\n}",
    ],
)
def test_extension_traits_follow_the_convention(tmp_path: Path, block: str) -> None:
    root = application(tmp_path)
    write(root, {"src/sqlite.rs": "use easy_ext::ext;\n" + block + "\n"})

    assert rules(root) == {"RS010"}


def test_an_extension_method_may_borrow_self_mutably(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": "use easy_ext::ext;\n#[ext(ConnectionExt)]\n"
            + "impl Connection {\n    fn copy(&mut self) {}\n}\n"
        },
    )

    assert findings(root) == []


def test_an_extension_of_an_option_may_name_its_argument(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": SQLITE
            + "struct Handle;\n#[ext(HandleExt)]\nimpl Option<Handle> {\n"
            + "    fn columns(&self) {}\n}\n"
        },
    )

    assert findings(root) == []


def test_a_panic_says_why(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(root, {"src/sqlite.rs": SQLITE + "fn check() { unreachable!(); }\n"})

    assert findings(root) == ["src/sqlite.rs:10: RS011"]


def test_getters_take_no_get_prefix(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "src/sqlite.rs": SQLITE
            + "struct Row;\nimpl Row {\n    fn get_name(&self) {}\n"
            + "    fn get_mut(&mut self) {}\n"
            + "    fn get_column(&self, index: usize) {}\n}\n"
        },
    )

    assert findings(root) == ["src/sqlite.rs:12: RS012"]


@pytest.mark.parametrize(
    ("changes", "expected"),
    [
        ({"Cargo.toml": MANIFEST.replace('"2024"', '"2021"')}, {"RS101"}),
        ({"Cargo.toml": MANIFEST.replace('rust-version = "1.95"\n', "")}, {"RS102"}),
        ({"Cargo.toml": MANIFEST.replace('"1.95"', '"1.94"')}, {"RS102"}),
        ({"rust-toolchain.toml": TOOLCHAIN.replace('"1.95.0"', '"stable"')}, {"RS103"}),
        (
            {"rust-toolchain.toml": TOOLCHAIN.replace('"minimal"', '"default"')},
            {"RS103"},
        ),
        ({"rust-toolchain.toml": TOOLCHAIN.replace('"clippy", ', "")}, {"RS103"}),
        ({"Cargo.toml": MANIFEST.replace('"forbid"', '"deny"')}, {"RS104"}),
        (
            {
                "Cargo.toml": MANIFEST.replace(
                    "priority = -1 }\nunwrap", "priority = 0 }\nunwrap"
                )
            },
            {"RS104"},
        ),
        (
            {
                "Cargo.toml": MANIFEST.replace(
                    'unwrap_used = "deny"', 'unwrap_used = "warn"'
                )
            },
            {"RS104"},
        ),
        (
            {"Cargo.toml": MANIFEST.replace('mod_module_files = "warn"\n', "")},
            {"RS104"},
        ),
        ({"clippy.toml": ""}, {"RS105"}),
        (
            {
                "Cargo.toml": MANIFEST.replace(
                    'anyhow = "1"',
                    'anyhow = { git = "https://example.org/anyhow", branch = "main" }',
                )
            },
            {"RS106"},
        ),
    ],
)
def test_manifest_toolchain_and_lints(
    tmp_path: Path, changes: dict[str, str], expected: set[str]
) -> None:
    root = application(tmp_path)
    write(root, changes)

    assert rules(root) == expected


def test_a_missing_toolchain_file_is_reported(tmp_path: Path) -> None:
    root = application(tmp_path)
    (root / "rust-toolchain.toml").unlink()

    assert rules(root) == {"RS103"}


def test_workspace_crates_sit_flat_in_crates(tmp_path: Path) -> None:
    workspace = (
        '[workspace]\nmembers = ["crates/*", "tools/demo"]\n\n'
        '[workspace.package]\nedition = "2024"\n'
    )
    member = MANIFEST.replace('edition = "2024"', "edition.workspace = true")
    write(
        tmp_path,
        {
            "Cargo.toml": workspace,
            "rust-toolchain.toml": TOOLCHAIN,
            "clippy.toml": "allow-unwrap-in-tests = true\n",
            "crates/demo/Cargo.toml": member,
            "crates/demo/src/main.rs": MAIN,
            "tools/demo/Cargo.toml": member,
            "tools/demo/src/main.rs": MAIN,
        },
    )

    assert findings(tmp_path) == ["tools/demo/Cargo.toml:1: RS107"]


def test_ignored_and_build_files_are_skipped(tmp_path: Path) -> None:
    root = application(tmp_path)
    write(
        root,
        {
            "target/debug/build/out.rs": "fn helper() {}\n",
            ".worktrees/other/Cargo.toml": "[",
        },
    )

    assert findings(root) == []
