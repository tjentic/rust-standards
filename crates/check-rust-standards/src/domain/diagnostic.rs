use std::{
    fmt,
    path::{Component, Path, PathBuf},
};

/// A rule the checker enforces, shown by its code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rule {
    /// An application re-exports nothing; a library re-exports only at its root.
    ReExport,
    /// A binary's root holds only imports, module declarations and `main`.
    ThinMain,
    /// `anyhow` stays in the binary.
    AnyhowAtEdge,
    /// Each error type derives `thiserror::Error`.
    DerivedError,
    /// An error message ends without punctuation.
    ErrorMessage,
    /// A boxed error is `Send + Sync`.
    SendableError,
    /// The domain does no I/O and imports no adapter.
    PureDomain,
    /// A module is named for its concept.
    ModuleName,
    /// Unit and integration tests sit where the testing convention puts them.
    TestLayout,
    /// An extension trait is named for its type, extends a borrowed type and borrows `self`.
    ExtensionTrait,
    /// A panic says why the state cannot occur.
    ReasonedPanic,
    /// A getter has no `get_` prefix.
    GetterName,
    /// `sql_query` is never given a `format!` string.
    FormattedSql,
    /// Edition 2024.
    Edition,
    /// `rust-version` names the minor the package targets.
    RustVersion,
    /// The toolchain file pins the channel, components and profile.
    Toolchain,
    /// The lint table turns on the agreed lints.
    Lints,
    /// `clippy.toml` allows `unwrap` in tests.
    ClippyConfig,
    /// A Git dependency is pinned to a full commit.
    GitPin,
    /// A workspace crate sits at `crates/<crate name>`.
    WorkspaceLayout,
}

impl Rule {
    /// The rule's code, such as `RS001`.
    pub fn code(self) -> &'static str {
        match self {
            Self::ReExport => "RS001",
            Self::ThinMain => "RS002",
            Self::AnyhowAtEdge => "RS003",
            Self::DerivedError => "RS004",
            Self::ErrorMessage => "RS005",
            Self::SendableError => "RS006",
            Self::PureDomain => "RS007",
            Self::ModuleName => "RS008",
            Self::TestLayout => "RS009",
            Self::ExtensionTrait => "RS010",
            Self::ReasonedPanic => "RS011",
            Self::GetterName => "RS012",
            Self::FormattedSql => "RS013",
            Self::Edition => "RS101",
            Self::RustVersion => "RS102",
            Self::Toolchain => "RS103",
            Self::Lints => "RS104",
            Self::ClippyConfig => "RS105",
            Self::GitPin => "RS106",
            Self::WorkspaceLayout => "RS107",
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

/// A breach of a rule at one line of a project file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Diagnostic {
    path: PathBuf,
    line: usize,
    rule: Rule,
    message: String,
}

impl Diagnostic {
    pub(crate) fn new(path: &Path, line: usize, rule: Rule, message: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            line,
            rule,
            message: message.into(),
        }
    }

    /// The file, relative to the checked root.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The line, counted from 1.
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn rule(&self) -> Rule {
        self.rule
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

/// `path:line: RULE message`, with `/` between the path's folders on every platform.
impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self
            .path
            .components()
            .filter_map(|component| match component {
                Component::Normal(name) => Some(name.to_string_lossy()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/");
        write!(
            formatter,
            "{path}:{}: {} {}",
            self.line, self.rule, self.message
        )
    }
}
