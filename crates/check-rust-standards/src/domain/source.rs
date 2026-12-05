mod rules;
mod scan;

use std::path::PathBuf;

use easy_ext::ext;
use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

use super::diagnostic::Diagnostic;
use scan::Scan;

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
        RustText(text).syntax()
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

/// The text of a Rust file.
struct RustText<'a>(&'a str);

impl RustText<'_> {
    /// The syntax of the file, accepting easy-ext's `pub(crate) impl str { … }`.
    ///
    /// That is not Rust grammar until the macro removes the visibility, and syn rejects it, so
    /// the visibility is dropped from the tokens before they are parsed. Spans stay those of the
    /// file.
    fn syntax(&self) -> syn::Result<syn::File> {
        let text = self.0.strip_prefix('\u{feff}').unwrap_or(self.0);
        let text = match text.strip_prefix("#!") {
            // A shebang line, left empty so the lines after it keep their numbers.
            Some(rest) if !RustText(rest).is_inner_attribute() => {
                text.find('\n').map_or("", |end| &text[end..])
            }
            _ => text,
        };
        let tokens: TokenStream = text.parse()?;
        syn::parse2(tokens.without_visible_impls())
    }

    /// Whether the text after a leading `#!` goes on to an inner attribute's `[`, past any
    /// whitespace and comments, rather than being a shebang line.
    fn is_inner_attribute(&self) -> bool {
        self.0.parse::<TokenStream>().is_ok_and(|tokens| {
            matches!(
                tokens.into_iter().next(),
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket
            )
        })
    }
}

/// Tokens as a file's syntax rewrites them.
#[ext(TokenStreamExt)]
impl TokenStream {
    /// The tokens without the visibility before an `impl` block.
    fn without_visible_impls(&self) -> TokenStream {
        let trees: Vec<TokenTree> = self.clone().into_iter().collect();
        let mut kept = Vec::with_capacity(trees.len());
        let mut index = 0;
        while index < trees.len() {
            if let Some(visibility) = trees.visibility_of_impl(index) {
                index += visibility;
                continue;
            }
            kept.push(match &trees[index] {
                TokenTree::Group(group) => {
                    let mut inner =
                        Group::new(group.delimiter(), group.stream().without_visible_impls());
                    inner.set_span(group.span());
                    TokenTree::Group(inner)
                }
                other => other.clone(),
            });
            index += 1;
        }
        kept.into_iter().collect()
    }
}

/// A run of tokens, read for an `impl` block's visibility.
#[ext(SliceExt)]
impl [TokenTree] {
    /// How many tokens of a visibility (`pub` or `pub(crate)`) start at `index`, when an `impl`
    /// block follows it, past any `default`, `const` or `unsafe`. An `impl(crate) trait`
    /// restriction is the visibility of a trait, not a block.
    fn visibility_of_impl(&self, index: usize) -> Option<usize> {
        let is_ident = |at: usize, name: &str| matches!(self.get(at), Some(TokenTree::Ident(ident)) if ident == name);
        let is_parenthesis = |at: usize| {
            matches!(
                self.get(at),
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis
            )
        };
        if !is_ident(index, "pub") {
            return None;
        }
        let visibility = if is_parenthesis(index + 1) { 2 } else { 1 };
        let mut at = index + visibility;
        while ["default", "const", "unsafe"]
            .iter()
            .any(|keyword| is_ident(at, keyword))
        {
            at += 1;
        }
        let restricts_trait = is_parenthesis(at + 1)
            && ["trait", "unsafe", "auto", "const"]
                .iter()
                .any(|keyword| is_ident(at + 2, keyword));
        (is_ident(at, "impl") && !restricts_trait).then_some(visibility)
    }
}
