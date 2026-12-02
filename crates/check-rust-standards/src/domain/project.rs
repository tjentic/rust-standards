use super::{diagnostic::Diagnostic, package::Package, source::Source};

/// A project's packages and the source files of their crates.
pub struct Project {
    packages: Vec<Package>,
    sources: Vec<Source>,
}

impl Project {
    pub(crate) fn new(packages: Vec<Package>, sources: Vec<Source>) -> Self {
        Self { packages, sources }
    }

    /// Every breach of the checked rules, ordered by file and line.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut found: Vec<Diagnostic> = self
            .packages
            .iter()
            .flat_map(Package::diagnostics)
            .chain(self.sources.iter().flat_map(Source::diagnostics))
            .collect();
        found.sort();
        found.dedup();
        found
    }
}
