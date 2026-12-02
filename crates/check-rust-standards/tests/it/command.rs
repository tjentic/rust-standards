use crate::project::{LIBRARY, Project};

#[test]
fn a_conforming_project_exits_zero_silently() {
    assert_eq!(
        Project::application().run_command(),
        (Some(0), String::new(), String::new())
    );
}

#[test]
fn each_finding_is_printed_and_the_exit_is_one() {
    let project = Project::application();
    project.write("src/lib.rs", &format!("{LIBRARY}pub use uuid::Uuid;\n"));

    assert_eq!(
        project.run_command(),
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

    let (code, out, error) = project.run_command();

    assert_eq!((code, out.as_str()), (Some(2), ""));
    assert!(error.starts_with("cannot parse the Rust in src"), "{error}");
}
