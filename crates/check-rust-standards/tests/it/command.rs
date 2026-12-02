use std::process::Command;

use crate::project::{LIBRARY, Project};

fn check(project: &Project) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_check-rust-standards"))
        .arg("--root")
        .arg(project.root())
        .output()
        .expect("the checker runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_conforming_project_exits_zero_silently() {
    assert_eq!(
        check(&Project::application()),
        (Some(0), String::new(), String::new())
    );
}

#[test]
fn each_finding_is_printed_and_the_exit_is_one() {
    let project = Project::application();
    project.write("src/lib.rs", &format!("{LIBRARY}pub use uuid::Uuid;\n"));

    assert_eq!(
        check(&project),
        (
            Some(1),
            "src/lib.rs:3: RS001 an application re-exports nothing; \
             import the item by its own path\n"
                .to_owned(),
            String::new()
        )
    );
}

#[test]
fn an_unreadable_project_exits_two_with_its_cause() {
    let project = Project::application();
    project.write("src/sqlite.rs", "fn broken( {\n");

    let (code, out, error) = check(&project);

    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert!(error.starts_with("cannot parse the Rust in src"), "{error}");
}
