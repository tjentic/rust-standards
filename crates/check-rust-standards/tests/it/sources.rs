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
fn a_test_only_module_file_may_do_io_and_is_left_to_review() {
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

    assert_eq!(project.findings(), Vec::<String>::new());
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
        "#[ext(PathExt)]\npub(crate) unsafe impl Path {\n    fn stored(text: &str) -> Self {}\n}",
        "#[ext(PathExt)]\npub default impl Path {\n    fn stored(text: &str) -> Self {}\n}",
        "mod inner {\n#[ext(PathExt)]\npub(super) impl Path {\n    fn stored(self) {}\n}\n}",
    ] {
        let project = Project::application();
        project.write("src/sqlite.rs", &format!("use easy_ext::ext;\n{block}\n"));

        assert_eq!(project.rules(), ["RS010"], "{block}");
    }
}

#[test]
fn a_file_is_read_whatever_opens_it() {
    let block = "use easy_ext::ext;\n#[ext(PathExt)]\nimpl Path {\n    fn stamp(self) {}\n}\n";
    for (opening, line) in [
        ("#!/usr/bin/env -S cargo +nightly -Zscript\n", 5),
        ("\u{feff}", 4),
        ("#![allow(dead_code)]\n", 5),
        ("#! /* why */ [allow(dead_code)]\n", 5),
        ("#!/* why */ [allow(\n    dead_code\n)]\n", 7),
    ] {
        let project = Project::application();
        project.write("src/sqlite.rs", &format!("{opening}{block}"));

        assert_eq!(
            project.findings(),
            [format!("src/sqlite.rs:{line}: RS010")],
            "{opening}"
        );
    }
}

#[test]
fn a_restricted_trait_is_not_an_impl_block() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        "pub impl(crate) trait Stamp {}\npub impl(crate) unsafe trait Seal {}\n",
    );

    assert_eq!(project.findings(), Vec::<String>::new());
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

#[test]
fn main_may_call_one_run_function() {
    let project = Project::application();
    project.write(
        "src/main.rs",
        "use std::process::ExitCode;\n\nfn main() -> ExitCode {\n    run()\n}\n\n\
         fn run() -> ExitCode {\n    ExitCode::SUCCESS\n}\n",
    );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn an_application_dispatches_commands_with_anyhow_in_its_cli_module() {
    let project = Project::application();
    project
        .write("src/lib.rs", &format!("{LIBRARY}pub mod cli;\n"))
        .write(
            "src/cli.rs",
            "use anyhow::Result;\n\npub fn run() -> Result<()> {\n    Ok(())\n}\n",
        );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_module_named_target_is_checked() {
    let project = Project::application();
    project
        .write("src/lib.rs", &format!("{LIBRARY}mod target;\n"))
        .write("src/target.rs", "mod inner;\n")
        .write("src/target/inner.rs", "pub(crate) use std::fs;\n");

    assert_eq!(project.findings(), ["src/target/inner.rs:1: RS001"]);
}

#[test]
fn only_boxed_errors_must_be_sendable() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}use std::error;\n\
             fn show(error: &dyn std::error::Error) {{}}\n\
             fn cause() -> Option<&'static (dyn std::error::Error + 'static)> {{ None }}\n\
             fn boxed() -> Box<dyn error::Error> {{ todo!(\"later\") }}\n"
        ),
    );

    assert_eq!(project.findings(), ["src/sqlite.rs:13: RS006"]);
}

#[test]
fn the_domain_may_hold_io_values_and_root_items() {
    let project = Project::application();
    project
        .write("src/lib.rs", &format!("{LIBRARY}pub struct Id;\n"))
        .write(
            "src/domain.rs",
            &format!(
                "{DOMAIN}use std::io;\nuse crate::Id;\n\
                 pub struct Failed(io::Error);\n\
                 pub struct Timestamp(u64);\n\
                 impl Timestamp {{ pub fn now(ms: u64) -> Self {{ Self(ms) }} }}\n\
                 fn stamp() -> Timestamp {{ Timestamp::now(0) }}\n\
                 #[cfg(all(test, unix))]\nmod tests {{\n    \
                 fn load() {{ let _ = std::fs::read(\"x\"); }}\n}}\n"
            ),
        );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn the_domain_may_not_read_io_through_an_imported_module_or_a_macro() {
    for line in [
        "use std::io;\nfn read() { let _ = io::stdin(); }",
        "fn show() -> String { format!(\"{:?}\", std::time::SystemTime::now()) }",
    ] {
        let project = Project::application();
        project.write("src/domain.rs", &format!("{DOMAIN}{line}\n"));

        assert_eq!(project.rules(), ["RS007"], "{line}");
    }
}

#[test]
fn test_support_may_be_named_freely_and_live_in_its_own_file() {
    let project = Project::application();
    project
        .write("tests/it/main.rs", "mod cards;\nmod common;\n")
        .write("tests/it/common.rs", "")
        .write(
            "src/sqlite.rs",
            &format!("{SQLITE}#[cfg(test)]\nmod support;\n"),
        )
        .write("src/sqlite/support.rs", "pub(crate) fn row() {}\n");

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_path_attribute_may_leave_the_folder() {
    let project = Project::application();
    project
        .write(
            "src/lib.rs",
            &format!("{LIBRARY}#[path = \"../generated/schema.rs\"]\nmod schema;\n"),
        )
        .write("generated/schema.rs", "mod tables;\n")
        .write("generated/tables.rs", "pub(crate) use std::fs;\n");

    assert_eq!(project.findings(), ["generated/tables.rs:1: RS001"]);
}

#[test]
fn a_library_re_exports_nothing_from_an_inline_module() {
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
            &format!("{LIBRARY}pub mod prelude {{\n    pub use crate::domain::card::Card;\n}}\n"),
        );

    assert_eq!(project.findings(), ["src/lib.rs:4: RS001"]);
}

#[test]
fn an_extension_is_named_for_its_type_not_a_type_argument() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        "use easy_ext::ext;\n#[ext(UtcExt)]\nimpl DateTime<Utc> {\n    fn day(&self) {}\n}\n",
    );

    assert_eq!(project.rules(), ["RS010"]);
}

#[test]
fn unit_tests_live_in_the_file_they_test() {
    let project = Project::application();
    project
        .write(
            "src/sqlite.rs",
            &format!("{SQLITE}#[cfg(test)]\nmod tests;\n"),
        )
        .write("src/sqlite/tests.rs", "");

    assert_eq!(project.findings(), ["src/sqlite.rs:11: RS009"]);
}

#[test]
fn a_nested_checkout_is_its_own_project() {
    let project = Project::application();
    project
        .write(
            ".worktrees/other/.git",
            "gitdir: ../../.git/worktrees/other\n",
        )
        .write(
            ".worktrees/other/Cargo.toml",
            "[package]\nname = \"other\"\n",
        )
        .write(".worktrees/other/src/main.rs", "fn helper() {}\n");

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn raw_sql_is_never_built_with_format() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}use diesel::sql_query;\nfn read(id: i64) {{\n    \
             sql_query(format!(\"SELECT {{id}}\"));\n    \
             diesel::sql_query(&format!(\"SELECT {{id}}\")).bind::<BigInt, _>(id);\n    \
             sql_query(\"SELECT ?\").bind::<BigInt, _>(id);\n    \
             let text = format!(\"SELECT {{id}}\");\n}}\n"
        ),
    );

    assert_eq!(
        project.findings(),
        ["src/sqlite.rs:12: RS013", "src/sqlite.rs:13: RS013"]
    );
}

#[test]
fn raw_sql_through_the_dsl_module_is_checked_too() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}use diesel::dsl::sql_query;\nfn read(id: i64) {{\n    \
             sql_query(format!(\"SELECT {{id}}\"));\n    \
             diesel::dsl::sql_query(&format!(\"SELECT {{id}}\"));\n}}\n"
        ),
    );

    assert_eq!(
        project.findings(),
        ["src/sqlite.rs:12: RS013", "src/sqlite.rs:13: RS013"]
    );
}

#[test]
fn a_statement_chosen_by_match_over_constants_is_not_flagged() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}use diesel::sql_query;\nfn read(count: bool) {{\n    \
             let statement = match count {{\n        \
             true => \"PRAGMA user_version = 1\",\n        \
             false => \"PRAGMA user_version = 2\",\n    }};\n    \
             sql_query(statement);\n    \
             sql_query(match count {{\n        \
             true => \"PRAGMA user_version = 1\",\n        \
             false => \"PRAGMA user_version = 2\",\n    }});\n}}\n"
        ),
    );

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_sql_query_function_of_another_library_is_not_diesels() {
    let project = Project::application();
    project.write(
        "src/sqlite.rs",
        &format!(
            "{SQLITE}fn sql_query(text: String) {{}}\nfn read(id: i64) {{\n    \
             sql_query(format!(\"SELECT {{id}}\"));\n}}\n"
        ),
    );

    assert_eq!(project.findings(), Vec::<String>::new());
}
