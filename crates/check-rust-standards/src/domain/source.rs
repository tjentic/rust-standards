mod rules;
mod scan;

use std::path::PathBuf;

use super::diagnostic::Diagnostic;
use scan::{Scan, StrExt};

/// The kind of crate a source file is compiled into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Crate {
    Library,
    Binary,
    Test,
}

/// A `mod name;` declaration, whose module lives in another file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Declaration {
    pub(crate) name: String,
    /// The inline modules (`mod a { … }`) the declaration sits in, outermost first.
    pub(crate) inline: Vec<String>,
    /// Its `#[path = "…"]` attribute.
    pub(crate) path: Option<String>,
    /// The declaration is compiled only for tests.
    pub(crate) test_only: bool,
}

/// A Rust file in a crate's module tree.
pub(crate) struct Source {
    path: PathBuf,
    crate_kind: Crate,
    module: Vec<String>,
    test_only: bool,
    application: bool,
    items: Vec<syn::Item>,
    scan: Scan,
}

impl Source {
    /// The syntax of a file's `text`.
    pub(crate) fn parse(text: &str) -> syn::Result<syn::File> {
        text.syntax()
    }

    /// The file at `path` holding `module` of a crate, `test_only` when every item in it is
    /// compiled only for tests, in a package that builds a binary when `application`.
    pub(crate) fn new(
        path: PathBuf,
        crate_kind: Crate,
        module: Vec<String>,
        test_only: bool,
        application: bool,
        syntax: syn::File,
    ) -> Self {
        let scan = Scan::of(&syntax);
        Self {
            path,
            crate_kind,
            module,
            test_only,
            application,
            items: syntax.items,
            scan,
        }
    }

    fn is_crate_root(&self) -> bool {
        self.module.is_empty()
    }

    /// The modules the file declares in other files.
    pub(crate) fn declarations(&self) -> impl Iterator<Item = Declaration> {
        self.scan
            .modules
            .iter()
            .filter(|module| !module.value.has_body)
            .map(|module| Declaration {
                name: module.value.name.clone(),
                inline: module.value.inline.clone(),
                path: module.value.path.clone(),
                test_only: module.in_test,
            })
    }

    /// Every breach of the source rules in this file.
    pub(crate) fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        found.extend(self.re_exports());
        found.extend(self.thin_main());
        found.extend(self.anyhow_at_edge());
        found.extend(self.error_types());
        found.extend(self.sendable_errors());
        found.extend(self.reasoned_panics());
        found.extend(self.pure_domain());
        found.extend(self.module_names());
        found.extend(self.unit_tests());
        found.extend(self.extension_traits());
        found.extend(self.getter_names());
        found.extend(self.formatted_sql());
        found
    }
}
