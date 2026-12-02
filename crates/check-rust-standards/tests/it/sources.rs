use crate::project::{DOMAIN, LIBRARY, MAIN, MANIFEST, Project, SQLITE, TOOLCHAIN};

#[test]
fn a_conforming_application_passes() {
    assert_eq!(Project::application().findings(), Vec::<String>::new());
}

#[test]
fn an_application_re_exports_nothing() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!("{SQLITE}pub(crate) use std::path::PathBuf;\n"),
    );

    assert_eq!(project.findings(), ["src/sqlite.rs:10: RS001"]);
}

#[test]
fn a_library_re_exports_only_at_its_root() {
    let project = Project::application();
    project
        .remove("src/main.rs")
        .write(
            "Cargo.toml",
            &MANIFEST.replace("anyhow = \"1\"\n", "").replace(
                "unreachable_pub = \"warn\"\n",
                "unreachable_pub = \"warn\"\nmissing_docs = \"warn\"\n",
            ),
        )
        .write(
            "rust-toolchain.toml",
            &TOOLCHAIN.replace("\"1.95.0\"", "\"stable\""),
        )
        .write(
            "src/lib.rs",
            &format!("{LIBRARY}pub use domain::card::Card;\n"),
        )
        .write("src/domain.rs", &format!("{DOMAIN}pub use card::Card;\n"));

    assert_eq!(project.findings(), ["src/domain.rs:2: RS001"]);
}

#[test]
fn main_holds_only_imports_modules_and_main() {
    let project = Project::application();
    project
        .write(
            "src/main.rs",
            &format!("mod cli;\n{MAIN}fn helper() {{}}\n\n#[cfg(test)]\nmod tests {{}}\n"),
        )
        .write("src/cli.rs", "pub(crate) fn run() {}\n");

    assert_eq!(
        project.findings(),
        ["src/main.rs:7: RS002", "src/main.rs:9: RS002"]
    );
}

#[test]
fn anyhow_stays_out_of_the_library() {
    let project = Project::application();
    project
        .write(
            "src/sqlite.rs",
            &format!("{SQLITE}pub(crate) fn open() -> anyhow::Result<()> {{ Ok(()) }}\n"),
        )
        .write("src/main.rs", &format!("use anyhow::Context;\n{MAIN}"));

    assert_eq!(project.findings(), ["src/sqlite.rs:10: RS003"]);
}

#[test]
fn error_types_derive_thiserror() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}#[derive(Debug)]\npub(crate) struct OpenError;\n\
             impl std::error::Error for OpenError {{}}\n\
             #[derive(Debug, thiserror::Error)]\n#[error(\"Cannot read the row.\")]\n\
             pub(crate) struct ReadError(#[source] Box<dyn std::error::Error>);\n\
             fn check() {{ unreachable!(); }}\n"
        ),
    );

    assert_eq!(
        project.findings(),
        [
            "src/sqlite.rs:11: RS004",
            "src/sqlite.rs:12: RS004",
            "src/sqlite.rs:14: RS005",
            "src/sqlite.rs:15: RS006",
            "src/sqlite.rs:16: RS011",
        ]
    );
}

#[test]
fn the_domain_does_no_io() {
    for line in [
        "use crate::sqlite::PathExt;",
        "use std::{fs, path::Path};",
        "fn now() { let _ = chrono::Utc::now(); }",
        "fn say() { println!(\"hi\"); }",
        "struct Board { cards: std::rc::Rc<Vec<u8>> }",
        "#[derive(serde::Serialize)]\nstruct Title(String);",
        "struct Title(String);\nimpl std::ops::Deref for Title {}",
    ] {
        let project = Project::application();
        project.write("src/domain.rs", &format!("{DOMAIN}{line}\n"));

        assert_eq!(project.rules(), ["RS007"], "{line}");
    }
}

#[test]
fn the_domain_may_name_itself_and_do_io_in_tests() {
    let project = Project::application();
    project.write(
        "src/domain.rs",
        &format!(
            "{DOMAIN}use crate::domain::card::Card;\n#[cfg(test)]\nmod tests {{\n    \
                 fn load() {{ let _ = std::fs::read(\"x\"); }}\n}}\n"
        ),
    );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_test_only_module_file_may_do_io() {
    let project = Project::application();
    project
        .write(
            "src/domain.rs",
            &format!("{DOMAIN}#[cfg(test)]\nmod fixtures;\n"),
        )
        .write(
            "src/domain/fixtures.rs",
            "fn load() { let _ = std::fs::read(\"x\"); }\n",
        );

    assert_eq!(project.rules(), ["RS009"]);
}

#[test]
fn modules_are_named_for_their_concept() {
    let project = Project::application();
    project
        .write("src/lib.rs", &format!("{LIBRARY}mod common;\n"))
        .write("src/common.rs", "");

    assert_eq!(project.findings(), ["src/lib.rs:3: RS008"]);
}

#[test]
fn unit_tests_sit_at_the_bottom_in_mod_tests() {
    let project = Project::application();
    project
        .write(
            "src/sqlite.rs",
            "#[cfg(test)]\nmod tests {}\n\nfn later() {}\n",
        )
        .write(
            "src/domain.rs",
            &format!("{DOMAIN}#[cfg(test)]\nmod checks {{}}\n"),
        );

    assert_eq!(
        project.findings(),
        ["src/domain.rs:3: RS009", "src/sqlite.rs:2: RS009"]
    );
}

#[test]
fn extension_traits_follow_the_convention() {
    for block in [
        "#[ext]\nimpl Path {\n    fn stamp(&self) {}\n}",
        "#[ext(Stamps)]\nimpl Path {\n    fn stamp(&self) {}\n}",
        "#[ext(PathBufExt)]\nimpl PathBuf {\n    fn stamp(&self) {}\n}",
        "#[ext(PathExt)]\nimpl Path {\n    fn stamp(self) {}\n}",
        "#[ext(PathExt)]\npub(crate) impl Path {\n    fn stored(text: &str) -> Self {}\n}",
    ] {
        let project = Project::application();
        project.write("src/sqlite.rs", &format!("use easy_ext::ext;\n{block}\n"));

        assert_eq!(project.rules(), ["RS010"], "{block}");
    }
}

#[test]
fn an_extension_may_borrow_self_mutably_and_name_a_type_argument() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        "use easy_ext::ext;\n#[ext(ConnectionExt)]\nimpl Connection {\n    \
         fn copy(&mut self) {}\n}\n#[ext(HandleExt)]\nimpl Option<Handle> {\n    \
         fn columns(&self) {}\n}\n",
    );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn getters_take_no_get_prefix() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}struct Row;\nimpl Row {{\n    fn get_name(&self) {{}}\n    \
             fn get_mut(&mut self) {{}}\n    fn get_column(&self, index: usize) {{}}\n}}\n"
        ),
    );

    assert_eq!(project.findings(), ["src/sqlite.rs:12: RS012"]);
}

#[test]
fn integration_tests_form_one_binary() {
    let project = Project::application();
    project
        .write("tests/cards.rs", "")
        .write("tests/board/main.rs", "");

    assert_eq!(
        project.findings(),
        ["tests/board/main.rs:1: RS009", "tests/cards.rs:1: RS009"]
    );
}

#[test]
fn build_output_is_skipped() {
    let project = Project::application();
    project.write("target/debug/build/Cargo.toml", "[");

    assert_eq!(project.findings(), Vec::<String>::new());
}
