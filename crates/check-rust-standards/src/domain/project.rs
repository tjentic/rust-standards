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

    /// Every breach of the checked rules, ordered by file and line.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        // A workspace with an application shares one exact toolchain pin with all its members.
        let pinned_workspaces: BTreeSet<&Path> = self
            .packages
            .iter()
            .filter(|member| member.application)
            .filter_map(|member| member.workspace.as_deref())
            .collect();
        let pins = |package: &Package| {
            package.application
                || package
                    .workspace
                    .as_deref()
                    .is_some_and(|root| pinned_workspaces.contains(root))
        };
        let mut found: Vec<Diagnostic> = self
            .manifests
            .iter()
            .flat_map(Manifest::diagnostics)
            .chain(
                self.packages
                    .iter()
                    .flat_map(|package| package.diagnostics(pins(package))),
            )
            .chain(self.sources.iter().flat_map(Source::diagnostics))
            .collect();
        found.sort();
        found.dedup();
        found
    }
}
