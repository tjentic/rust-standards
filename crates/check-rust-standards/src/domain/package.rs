use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
    str::FromStr,
};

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

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new(""))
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

/// A Rust minor release, such as `1.95`, as `rust-version` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Minor {
    major: u64,
    minor: u64,
}

impl Minor {
    /// The minor a `rust-version` of `X.Y` names, or `None` for an operator or patch number.
    pub(crate) fn from_rust_version(text: &str) -> Option<Self> {
        if !text.starts_with(|first: char| first.is_ascii_digit()) {
            return None;
        }
        let comparator = semver::Comparator::from_str(text).ok()?;
        let plain = comparator.op == semver::Op::Caret
            && comparator.patch.is_none()
            && comparator.pre.is_empty();
        Some(Self {
            major: comparator.major,
            minor: comparator.minor.filter(|_| plain)?,
        })
    }
}

/// The channel a `rust-toolchain.toml` selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Channel {
    Stable,
    /// An exact `X.Y.Z` release.
    Release(Minor),
    /// Anything else, such as `nightly` or `1.95`.
    Other,
}

impl Channel {
    /// The channel a toolchain file names; anything but `stable` or `X.Y.Z` is `Other`.
    pub(crate) fn from_name(text: &str) -> Self {
        if text == "stable" {
            return Self::Stable;
        }
        match semver::Version::parse(text) {
            Ok(version) if version.pre.is_empty() && version.build.is_empty() => {
                Self::Release(Minor {
                    major: version.major,
                    minor: version.minor,
                })
            }
            _ => Self::Other,
        }
    }
}

/// The `rust-toolchain.toml` that applies to a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Toolchain {
    pub(crate) file: Document,
    pub(crate) channel: Option<Channel>,
    pub(crate) components: Vec<String>,
    pub(crate) profile: Option<String>,
}

/// The `clippy.toml` that applies to a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Clippy {
    pub(crate) file: PathBuf,
    pub(crate) allows_unwrap_in_tests: bool,
}

/// A Git revision a dependency names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Revision(String);

impl Revision {
    pub(crate) fn new(text: String) -> Self {
        Self(text)
    }

    /// Whether the revision is a full commit rather than a short hash, branch or tag.
    fn is_commit(&self) -> bool {
        self.0.len() == 40 && self.0.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}

/// A dependency fetched from a Git repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GitDependency {
    pub(crate) name: String,
    pub(crate) repository: String,
    pub(crate) rev: Option<Revision>,
}

/// A `Cargo.toml` and the Git dependencies written in it, workspace tables and patches included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub(crate) file: Document,
    pub(crate) git_dependencies: Vec<GitDependency>,
}

impl Manifest {
    /// Each Git dependency not pinned to a full commit.
    pub(crate) fn diagnostics(&self) -> Vec<Diagnostic> {
        self.git_dependencies
            .iter()
            .filter(|dependency| !dependency.rev.as_ref().is_some_and(Revision::is_commit))
            .map(|dependency| {
                self.file.diagnostic(
                    &dependency.repository,
                    Rule::GitPin,
                    format!(
                        "pin git dependency {} to a full commit with rev",
                        dependency.name
                    ),
                )
            })
            .collect()
    }
}

/// A Cargo package as its files on disk configure it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Package {
    pub(crate) manifest: Document,
    pub(crate) name: String,
    /// The package has a binary target.
    pub(crate) application: bool,
    /// The folder of the workspace root whose members include the package, if any.
    pub(crate) workspace: Option<PathBuf>,
    pub(crate) edition: Option<String>,
    /// `rust-version`, if it names a minor.
    pub(crate) rust_version: Option<Minor>,
    /// The names of its normal dependencies.
    pub(crate) dependencies: Vec<String>,
    pub(crate) lints: Lints,
    pub(crate) toolchain: Option<Toolchain>,
    pub(crate) clippy: Option<Clippy>,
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
    fn folder(&self) -> &Path {
        self.manifest.folder()
    }

    /// Every breach in the package's manifest, toolchain, lint settings and test layout.
    /// `pinned` says whether its toolchain must be an exact release, which holds when the
    /// package, or another member of its workspace, builds a binary.
    pub(crate) fn diagnostics(&self, pinned: bool) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        if self.edition.as_deref() != Some("2024") {
            found.push(self.manifest.diagnostic(
                "edition",
                Rule::Edition,
                r#"set edition = "2024""#,
            ));
        }
        found.extend(self.toolchain_diagnostics(pinned));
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
        if let Some(workspace) = self
            .workspace
            .as_deref()
            .filter(|root| *root != self.folder())
        {
            let expected = workspace.join("crates").join(&self.name);
            if self.folder() != expected {
                let shown = expected
                    .components()
                    .filter_map(|component| match component {
                        Component::Normal(name) => Some(name.to_string_lossy()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("/");
                found.push(Diagnostic::new(
                    self.manifest.path(),
                    1,
                    Rule::WorkspaceLayout,
                    format!("place workspace crate {} at {shown}", self.name),
                ));
            }
        }
        found.extend(self.integration_layout());
        found
    }

    fn toolchain_diagnostics(&self, pinned: bool) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        if self.rust_version.is_none() {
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
        match (&toolchain.channel, pinned) {
            (Some(Channel::Release(pin)), true) => {
                if self.application && self.rust_version.is_some_and(|version| version != *pin) {
                    found.push(self.manifest.diagnostic(
                        "rust-version",
                        Rule::RustVersion,
                        format!(
                            r#"set rust-version to "{}.{}", the channel's minor"#,
                            pin.major, pin.minor
                        ),
                    ));
                }
            }
            (_, true) => found.push(file.diagnostic(
                "channel",
                Rule::Toolchain,
                "pin an application's channel to an exact X.Y.Z release",
            )),
            (Some(Channel::Stable), false) => {}
            (_, false) => found.push(file.diagnostic(
                "channel",
                Rule::Toolchain,
                r#"track channel = "stable" in a library"#,
            )),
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
        let tests = self.folder().join("tests");
        self.tests
            .iter()
            .filter(|path| {
                let parts = path
                    .strip_prefix(&tests)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minor_is_two_plain_numbers() {
        assert_eq!(
            Minor::from_rust_version("1.95"),
            Some(Minor {
                major: 1,
                minor: 95
            })
        );
        for text in ["1", "1.95.0", "^1.95", ">=1.95", "1.95-beta", "x"] {
            assert_eq!(Minor::from_rust_version(text), None, "{text}");
        }
    }

    #[test]
    fn a_channel_is_stable_an_exact_release_or_other() {
        assert_eq!(Channel::from_name("stable"), Channel::Stable);
        assert_eq!(
            Channel::from_name("1.95.0"),
            Channel::Release(Minor {
                major: 1,
                minor: 95
            })
        );
        for text in ["1.95", "nightly", "1.95.0-beta.1"] {
            assert_eq!(Channel::from_name(text), Channel::Other, "{text}");
        }
    }

    #[test]
    fn a_commit_is_forty_hexadecimal_digits_in_either_case() {
        assert!(Revision::new("a".repeat(40)).is_commit());
        assert!(Revision::new("A".repeat(40)).is_commit());
        assert!(!Revision::new("a".repeat(7)).is_commit());
        assert!(!Revision::new("main".to_owned()).is_commit());
    }
}
