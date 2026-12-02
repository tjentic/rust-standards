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
