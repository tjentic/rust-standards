use crate::project::{MAIN, MANIFEST, Project, TOOLCHAIN};

#[test]
fn a_library_package_takes_no_anyhow() {
    let project = Project::application();
    project.remove("src/main.rs").write(
        "rust-toolchain.toml",
        &TOOLCHAIN.replace("\"1.95.0\"", "\"stable\""),
    );

    assert_eq!(project.rules(), ["RS003", "RS104"]);
}

#[test]
fn manifest_toolchain_and_lints() {
    let cases = [
        (
            "Cargo.toml",
            MANIFEST.replace("\"2024\"", "\"2021\""),
            "RS101",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("rust-version = \"1.95\"\n", ""),
            "RS102",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("\"1.95\"", "\"1.94\""),
            "RS102",
        ),
        (
            "rust-toolchain.toml",
            TOOLCHAIN.replace("\"1.95.0\"", "\"stable\""),
            "RS103",
        ),
        (
            "rust-toolchain.toml",
            TOOLCHAIN.replace("\"minimal\"", "\"default\""),
            "RS103",
        ),
        (
            "rust-toolchain.toml",
            TOOLCHAIN.replace("\"clippy\", ", ""),
            "RS103",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("\"forbid\"", "\"deny\""),
            "RS104",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("priority = -1 }\nunwrap", "priority = 0 }\nunwrap"),
            "RS104",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("unwrap_used = \"deny\"", "unwrap_used = \"warn\""),
            "RS104",
        ),
        (
            "Cargo.toml",
            MANIFEST.replace("mod_module_files = \"warn\"\n", ""),
            "RS104",
        ),
        ("clippy.toml", String::new(), "RS105"),
        (
            "Cargo.toml",
            MANIFEST.replace(
                "anyhow = \"1\"",
                "anyhow = { git = \"https://example.org/anyhow\", branch = \"main\" }",
            ),
            "RS106",
        ),
    ];
    for (file, text, rule) in cases {
        let project = Project::application();
        project.write(file, &text);

        assert_eq!(project.rules(), [rule], "{text}");
    }
}

#[test]
fn a_missing_toolchain_file_is_reported() {
    let project = Project::application();
    project.remove("rust-toolchain.toml");

    assert_eq!(project.rules(), ["RS103"]);
}

#[test]
fn workspace_crates_sit_flat_in_crates() {
    let member = MANIFEST.replace("edition = \"2024\"", "edition.workspace = true");
    let project = Project::empty();
    project
        .write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\", \"tools/demo\"]\n\n\
             [workspace.package]\nedition = \"2024\"\n",
        )
        .write("rust-toolchain.toml", TOOLCHAIN)
        .write("clippy.toml", "allow-unwrap-in-tests = true\n")
        .write("crates/demo/Cargo.toml", &member)
        .write("crates/demo/src/main.rs", MAIN)
        .write("tools/demo/Cargo.toml", &member)
        .write("tools/demo/src/main.rs", MAIN);

    assert_eq!(project.findings(), ["tools/demo/Cargo.toml:1: RS107"]);
}

#[test]
fn a_hidden_clippy_file_counts() {
    let project = Project::application();
    project
        .remove("clippy.toml")
        .write(".clippy.toml", "allow-unwrap-in-tests = true\n");

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn every_git_dependency_is_pinned_where_it_is_written() {
    let commit = "0123456789ABCDEF0123456789ABCDEF01234567";
    let project = Project::application();
    project.write(
        "Cargo.toml",
        &format!(
            "{MANIFEST}\n[dev-dependencies]\nfixture = {{ git = \"https://example.org/fixture\", rev = \"{commit}\" }}\n\n\
             [patch.crates-io]\nanyhow = {{ git = \"https://example.org/anyhow\" }}\n"
        ),
    );

    assert_eq!(project.findings(), ["Cargo.toml:25: RS106"]);
}

#[test]
fn an_excluded_package_is_its_own_project() {
    let project = Project::application();
    project
        .write(
            "Cargo.toml",
            &format!("{MANIFEST}\n[workspace]\nexclude = [\"fixtures/other\"]\n"),
        )
        .write("fixtures/other/Cargo.toml", MANIFEST)
        .write("fixtures/other/src/main.rs", MAIN);

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_library_in_an_application_workspace_targets_its_own_minor() {
    let member = |name: &str, version: &str| {
        MANIFEST
            .replace("name = \"demo\"", &format!("name = \"{name}\""))
            .replace("\"1.95\"", &format!("\"{version}\""))
    };
    let project = Project::empty();
    project
        .write("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n")
        .write("rust-toolchain.toml", TOOLCHAIN)
        .write("clippy.toml", "allow-unwrap-in-tests = true\n")
        .write("crates/app/Cargo.toml", &member("app", "1.95"))
        .write("crates/app/src/main.rs", MAIN)
        .write(
            "crates/core/Cargo.toml",
            &member("core", "1.80")
                .replace("anyhow = \"1\"\n", "")
                .replace(
                    "unreachable_pub = \"warn\"\n",
                    "unreachable_pub = \"warn\"\nmissing_docs = \"warn\"\n",
                ),
        )
        .write("crates/core/src/lib.rs", "");

    assert_eq!(project.findings(), Vec::<String>::new());
}

#[test]
fn a_members_glob_matches_one_folder_level() {
    let project = Project::application();
    project
        .write(
            "Cargo.toml",
            &format!("{MANIFEST}\n[workspace]\nmembers = [\"crates/*\"]\n"),
        )
        .write("crates/a/Cargo.toml", "[workspace]\n")
        .write("crates/a/inner/Cargo.toml", MANIFEST)
        .write("crates/a/inner/src/main.rs", MAIN);

    assert_eq!(project.findings(), Vec::<String>::new());
}
