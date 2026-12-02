use std::{collections::BTreeSet, fs, path::Path, process::Command};

use check_rust_standards::checkout::Checkout;
use tempfile::TempDir;

pub(crate) const MANIFEST: &str = r#"[package]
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
"#;

pub(crate) const TOOLCHAIN: &str = r#"[toolchain]
channel = "1.95.0"
components = ["clippy", "rustfmt"]
profile = "minimal"
"#;

pub(crate) const LIBRARY: &str = "pub mod domain;\nmod sqlite;\n";

pub(crate) const MAIN: &str = "use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::SUCCESS
}
";

pub(crate) const DOMAIN: &str = "pub mod card;\n";

const CARD: &str = r#"#[derive(Debug, thiserror::Error)]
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
"#;

pub(crate) const SQLITE: &str = "use easy_ext::ext;
use std::path::Path;

#[ext(PathExt)]
pub(crate) impl Path {
    fn stamp(&self) -> String {
        String::new()
    }
}
";

/// A project folder that is deleted when the test ends.
pub(crate) struct Project {
    folder: TempDir,
}

impl Project {
    pub(crate) fn empty() -> Self {
        Self {
            folder: TempDir::new().expect("the system has a temporary folder"),
        }
    }

    /// A small application that meets every checked rule.
    pub(crate) fn application() -> Self {
        let project = Self::empty();
        project
            .write("Cargo.toml", MANIFEST)
            .write("rust-toolchain.toml", TOOLCHAIN)
            .write("clippy.toml", "allow-unwrap-in-tests = true\n")
            .write("src/lib.rs", LIBRARY)
            .write("src/main.rs", MAIN)
            .write("src/domain.rs", DOMAIN)
            .write("src/domain/card.rs", CARD)
            .write("src/sqlite.rs", SQLITE)
            .write("tests/it/main.rs", "mod cards;\n")
            .write("tests/it/cards.rs", "#[test]\nfn finishes() {}\n");
        project
    }

    pub(crate) fn root(&self) -> &Path {
        self.folder.path()
    }

    pub(crate) fn write(&self, name: &str, text: &str) -> &Self {
        let path = self.root().join(name);
        fs::create_dir_all(path.parent().expect("a file has a folder"))
            .expect("the project folder is writable");
        fs::write(path, text).expect("the project folder is writable");
        self
    }

    pub(crate) fn remove(&self, name: &str) -> &Self {
        fs::remove_file(self.root().join(name)).expect("the file exists");
        self
    }

    /// Each finding as `path:line: RULE`.
    pub(crate) fn findings(&self) -> Vec<String> {
        Checkout::open(self.root())
            .expect("the project folder exists")
            .read()
            .expect("the project is readable")
            .diagnostics()
            .iter()
            .map(|diagnostic| {
                let path = diagnostic
                    .path()
                    .iter()
                    .map(|part| part.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                format!("{path}:{}: {}", diagnostic.line(), diagnostic.rule())
            })
            .collect()
    }

    /// The rules broken, in order and once each.
    pub(crate) fn rules(&self) -> Vec<String> {
        Checkout::open(self.root())
            .expect("the project folder exists")
            .read()
            .expect("the project is readable")
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.rule().to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// The installed command's exit code, standard output and standard error for this project.
    pub(crate) fn run_command(&self) -> (Option<i32>, String, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_check-rust-standards"))
            .arg("--root")
            .arg(self.root())
            .output()
            .expect("the checker runs");
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}
