use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use easy_ext::ext;

use super::diagnostic::{Diagnostic, Rule};

/// A project file's path, relative to the checked root, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Document {
    path: PathBuf,
    text: String,
}

impl Document {
    pub(crate) fn new(path: PathBuf, text: String) -> Self {
        Self { path, text }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The first line that mentions `needle`, or 1.
    fn line_of(&self, needle: &str) -> usize {
        self.text
            .lines()
            .position(|line| line.contains(needle))
            .map_or(1, |index| index + 1)
    }

    fn diagnostic(&self, needle: &str, rule: Rule, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(&self.path, self.line_of(needle), rule, message)
    }
}

/// How strictly a lint is enforced, in increasing order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Level {
    Allow,
    Warn,
    Deny,
    Forbid,
}

impl Level {
    fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Warn => "warn",
            Self::Deny => "deny",
            Self::Forbid => "forbid",
        }
    }
}

/// A lint's setting in a lint table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Lint {
    pub(crate) level: Level,
    pub(crate) priority: i8,
}

/// The lint table, by tool (`rust`, `clippy`) and lint name.
pub(crate) type Lints = HashMap<(String, String), Lint>;

/// The `rust-toolchain.toml` that applies to a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Toolchain {
    pub(crate) file: Document,
    pub(crate) channel: Option<String>,
    pub(crate) components: Vec<String>,
    pub(crate) profile: Option<String>,
}

/// The `clippy.toml` that applies to a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Clippy {
    pub(crate) file: PathBuf,
    pub(crate) allows_unwrap_in_tests: bool,
}

/// A dependency fetched from a Git repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GitDependency {
    pub(crate) name: String,
    pub(crate) repository: String,
    pub(crate) rev: Option<String>,
}

/// A Cargo package as its files on disk configure it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Package {
    pub(crate) manifest: Document,
    pub(crate) name: String,
    /// The package builds a binary.
    pub(crate) application: bool,
    /// A package in its workspace builds a binary, so the workspace pins its toolchain exactly.
    pub(crate) pinned: bool,
    pub(crate) edition: Option<String>,
    pub(crate) rust_version: Option<String>,
    /// The names of its normal dependencies.
    pub(crate) dependencies: Vec<String>,
    pub(crate) git_dependencies: Vec<GitDependency>,
    pub(crate) lints: Lints,
    pub(crate) toolchain: Option<Toolchain>,
    pub(crate) clippy: Option<Clippy>,
    /// The workspace root's folder, when the package is a member in another folder.
    pub(crate) member_of: Option<PathBuf>,
    /// The `.rs` files under its `tests` folder.
    pub(crate) tests: Vec<PathBuf>,
}

const REQUIRED_LINTS: [(&str, &str, Level); 6] = [
    ("rust", "unsafe_code", Level::Forbid),
    ("rust", "unreachable_pub", Level::Warn),
    ("clippy", "unwrap_used", Level::Deny),
    ("clippy", "mod_module_files", Level::Warn),
    ("clippy", "module_name_repetitions", Level::Warn),
    ("rust", "missing_docs", Level::Warn),
];

impl Package {
    fn directory(&self) -> &Path {
        self.manifest.path().parent().unwrap_or(Path::new(""))
    }

    /// Every breach in the package's manifest, toolchain, lint settings and test layout.
    pub(crate) fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        if self.edition.as_deref() != Some("2024") {
            found.push(self.manifest.diagnostic(
                "edition",
                Rule::Edition,
                r#"set edition = "2024""#,
            ));
        }
        found.extend(self.toolchain_diagnostics());
        found.extend(self.lint_diagnostics());
        if !self
            .clippy
            .as_ref()
            .is_some_and(|clippy| clippy.allows_unwrap_in_tests)
        {
            let path = self
                .clippy
                .as_ref()
                .map_or(self.manifest.path(), |clippy| &clippy.file);
            found.push(Diagnostic::new(
                path,
                1,
                Rule::ClippyConfig,
                "set allow-unwrap-in-tests = true in clippy.toml",
            ));
        }
        if !self.application && self.dependencies.iter().any(|name| name == "anyhow") {
            found.push(self.manifest.diagnostic(
                "anyhow",
                Rule::AnyhowAtEdge,
                "a library returns its own errors; drop anyhow",
            ));
        }
        for dependency in &self.git_dependencies {
            if !dependency.rev.as_deref().is_some_and(str::is_commit) {
                found.push(self.manifest.diagnostic(
                    &dependency.repository,
                    Rule::GitPin,
                    format!(
                        "pin git dependency {} to a full commit with rev",
                        dependency.name
                    ),
                ));
            }
        }
        if let Some(workspace) = &self.member_of {
            let expected = workspace.join("crates").join(&self.name);
            if self.directory() != expected {
                found.push(Diagnostic::new(
                    self.manifest.path(),
                    1,
                    Rule::WorkspaceLayout,
                    format!(
                        "place workspace crate {} at {}",
                        self.name,
                        expected.display()
                    ),
                ));
            }
        }
        found.extend(self.integration_layout());
        found
    }

    fn toolchain_diagnostics(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        let minor = self.rust_version.as_deref().and_then(str::minor_version);
        if minor.is_none() {
            found.push(self.manifest.diagnostic(
                "rust-version",
                Rule::RustVersion,
                r#"set rust-version to the minor the package targets, such as "1.95""#,
            ));
        }
        let Some(toolchain) = &self.toolchain else {
            found.push(Diagnostic::new(
                self.manifest.path(),
                1,
                Rule::Toolchain,
                "add a rust-toolchain.toml beside Cargo.toml",
            ));
            return found;
        };
        let file = &toolchain.file;
        let channel = toolchain.channel.as_deref().unwrap_or_default();
        let exact = channel.release_minor();
        if self.pinned {
            match (exact, minor) {
                (None, _) => found.push(file.diagnostic(
                    "channel",
                    Rule::Toolchain,
                    "pin an application's channel to an exact X.Y.Z release",
                )),
                (Some(pin), Some(version)) if pin != version => {
                    found.push(self.manifest.diagnostic(
                        "rust-version",
                        Rule::RustVersion,
                        format!(
                            r#"set rust-version to "{}.{}", the channel's minor"#,
                            pin.0, pin.1
                        ),
                    ));
                }
                _ => {}
            }
        } else if channel != "stable" {
            found.push(file.diagnostic(
                "channel",
                Rule::Toolchain,
                r#"track channel = "stable" in a library"#,
            ));
        }
        if !["clippy", "rustfmt"].iter().all(|component| {
            toolchain
                .components
                .iter()
                .any(|listed| listed == component)
        }) {
            found.push(file.diagnostic(
                "components",
                Rule::Toolchain,
                r#"install components = ["clippy", "rustfmt"]"#,
            ));
        }
        if toolchain.profile.as_deref() != Some("minimal") {
            found.push(file.diagnostic("profile", Rule::Toolchain, r#"set profile = "minimal""#));
        }
        found
    }

    fn lint(&self, tool: &str, name: &str) -> Option<Lint> {
        self.lints.get(&(tool.to_owned(), name.to_owned())).copied()
    }

    fn lint_diagnostics(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        for group in ["all", "pedantic"] {
            let set = self
                .lint("clippy", group)
                .is_some_and(|lint| lint.level >= Level::Warn && lint.priority < 0);
            if !set {
                found.push(self.manifest.diagnostic(
                    "[lints",
                    Rule::Lints,
                    format!(r#"set clippy {group} = {{ level = "warn", priority = -1 }}"#),
                ));
            }
        }
        for (tool, name, minimum) in REQUIRED_LINTS {
            if name == "missing_docs" && self.application {
                continue;
            }
            if self
                .lint(tool, name)
                .is_none_or(|lint| lint.level < minimum)
            {
                found.push(self.manifest.diagnostic(
                    "[lints",
                    Rule::Lints,
                    format!(r#"set {tool} {name} = "{}" or stricter"#, minimum.as_str()),
                ));
            }
        }
        found
    }

    fn integration_layout(&self) -> Vec<Diagnostic> {
        self.tests
            .iter()
            .filter(|path| {
                let parts = path
                    .strip_prefix(self.directory().join("tests"))
                    .map(|inner| inner.iter().collect::<Vec<_>>())
                    .unwrap_or_default();
                parts.len() == 1 || (parts.len() == 2 && parts[1] == "main.rs" && parts[0] != "it")
            })
            .map(|path| {
                Diagnostic::new(
                    path,
                    1,
                    Rule::TestLayout,
                    "make integration tests modules of the one binary tests/it/main.rs",
                )
            })
            .collect()
    }
}

/// Version and revision text in Cargo and rustup files.
#[ext(StrExt)]
impl str {
    /// Whether this is a full 40-character Git commit.
    fn is_commit(&self) -> bool {
        self.len() == 40
            && self
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    }

    /// `X.Y` as numbers.
    fn minor_version(&self) -> Option<(u32, u32)> {
        let (major, minor) = self.split_once('.')?;
        Some((major.parse().ok()?, minor.parse().ok()?))
    }

    /// The minor of an exact `X.Y.Z` release.
    fn release_minor(&self) -> Option<(u32, u32)> {
        let (version, patch) = self.rsplit_once('.')?;
        patch.parse::<u32>().ok()?;
        version.minor_version()
    }
}
