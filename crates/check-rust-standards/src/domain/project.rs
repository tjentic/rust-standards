use std::{collections::BTreeSet, path::Path};

use super::{
    diagnostic::Diagnostic,
    package::{Manifest, Package},
    source::Source,
};

/// A project's manifests, packages and the source files of their crates.
pub struct Project {
    manifests: Vec<Manifest>,
    packages: Vec<Package>,
    sources: Vec<Source>,
}

impl Project {
    pub(crate) fn new(
        manifests: Vec<Manifest>,
        packages: Vec<Package>,
        sources: Vec<Source>,
    ) -> Self {
        Self {
            manifests,
            packages,
            sources,
        }
    }

    /// Whether `package` must pin an exact toolchain: it builds a binary, or another member of
    /// its workspace does, and the workspace shares one toolchain file.
    fn pins(&self, package: &Package) -> bool {
        let applications: BTreeSet<&Path> = self
            .packages
            .iter()
            .filter(|member| member.application)
            .filter_map(|member| member.workspace.as_deref())
            .collect();
        package.application
            || package
                .workspace
                .as_deref()
                .is_some_and(|root| applications.contains(root))
    }

    /// Every breach of the checked rules, ordered by file and line.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut found: Vec<Diagnostic> = self
            .manifests
            .iter()
            .flat_map(Manifest::diagnostics)
            .chain(
                self.packages
                    .iter()
                    .flat_map(|package| package.diagnostics(self.pins(package))),
            )
            .chain(self.sources.iter().flat_map(Source::diagnostics))
            .collect();
        found.sort();
        found.dedup();
        found
    }
}
