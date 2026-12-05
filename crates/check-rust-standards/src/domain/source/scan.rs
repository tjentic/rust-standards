use easy_ext::ext;
use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::{
    Attribute, Expr, Ident, ImplItemFn, Item, ItemImpl, ItemMod, ItemUse, LitStr, Path,
    ReceiverKind, Token, Type, UseTree, Visibility,
    parse::ParseStream,
    punctuated::Punctuated,
    spanned::Spanned,
    visit::{self, Visit},
};

/// A fact found at a line, and whether that line is compiled only for tests.
pub(super) struct Located<T> {
    pub(super) value: T,
    pub(super) line: usize,
    pub(super) in_test: bool,
}

/// A path the file names, its segments joined with `::` and without generic arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ItemPath(pub(super) String);

impl ItemPath {
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// A `use` declaration's visibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Exposure {
    /// `pub use`.
    Public,
    /// `pub(crate) use` and the like.
    Restricted,
}

/// A `use` declaration with a visibility, which re-exports what it imports.
pub(super) struct ReExport {
    pub(super) exposure: Exposure,
    /// It sits inside an inline module rather than at the file's top level.
    pub(super) nested: bool,
}

pub(super) struct MacroCall {
    /// The macro's path, such as `println` or `anyhow::bail`.
    pub(super) path: String,
    pub(super) has_arguments: bool,
}

pub(super) struct TypeItem {
    pub(super) name: String,
    /// The last segment of each derived trait.
    pub(super) derives: Vec<String>,
}

/// How a method takes `self`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Receiver {
    Borrowed,
    Owned,
    Missing,
}

pub(super) struct Method {
    pub(super) name: String,
    pub(super) receiver: Receiver,
    pub(super) inputs: usize,
}

/// An `#[ext]` attribute and the trait name it gives, if any.
pub(super) struct Extension {
    pub(super) name: Option<String>,
    pub(super) line: usize,
}

pub(super) struct Impl {
    /// The implemented trait's path, for a trait impl.
    pub(super) trait_path: Option<String>,
    /// The implementing type's last path segment, such as `PathBuf` or `Option`.
    pub(super) outer: String,
    /// The names an extension of the implementing type may take, capitalised: `str` gives
    /// `Str`, `[T]` gives `Slice`, `DateTime<Utc>` gives `DateTime`, and a standard container
    /// adds what it holds, so `Option<Handle>` gives `Option` and `Handle`.
    pub(super) names: Vec<String>,
    pub(super) extension: Option<Extension>,
    pub(super) methods: Vec<Located<Method>>,
}

pub(super) struct Module {
    pub(super) name: String,
    pub(super) inline: Vec<String>,
    pub(super) has_body: bool,
    pub(super) path: Option<String>,
}

/// The facts the source rules read, gathered in one pass over a file.
#[derive(Default)]
pub(super) struct Scan {
    pub(super) re_exports: Vec<Located<ReExport>>,
    /// Each path a `use` declaration imports, its tree expanded to full paths.
    pub(super) imports: Vec<Located<ItemPath>>,
    /// Every other path the file names, as written.
    pub(super) paths: Vec<Located<ItemPath>>,
    pub(super) macros: Vec<Located<MacroCall>>,
    /// The callee of each `sql_query` call whose argument is a `format!` string, with or
    /// without `&`, as written.
    pub(super) formatted_queries: Vec<Located<ItemPath>>,
    /// The bounds of each boxed `dyn` type (`Box<dyn …>`), by path.
    pub(super) boxed_objects: Vec<Located<Vec<String>>>,
    pub(super) types: Vec<Located<TypeItem>>,
    pub(super) impls: Vec<Located<Impl>>,
    pub(super) error_messages: Vec<Located<String>>,
    pub(super) modules: Vec<Located<Module>>,
}

impl Scan {
    pub(super) fn of(file: &syn::File) -> Self {
        let mut scanner = Scanner::default();
        scanner.visit_file(file);
        scanner.scan
    }
}

/// Where a token sits in its file.
#[ext(SpanExt)]
pub(super) impl Span {
    /// The line the span starts on, counted from 1.
    fn line(&self) -> usize {
        self.start().line
    }
}

/// Paths as the rules compare them.
#[ext(PathExt)]
impl Path {
    /// The segments joined with `::`, without generic arguments.
    fn joined(&self) -> String {
        self.segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::")
    }
}

/// Every kind of item's outer attributes.
#[ext(ItemExt)]
impl Item {
    fn attributes(&self) -> &[Attribute] {
        match self {
            Item::Const(item) => &item.attrs,
            Item::Enum(item) => &item.attrs,
            Item::ExternCrate(item) => &item.attrs,
            Item::Fn(item) => &item.attrs,
            Item::ForeignMod(item) => &item.attrs,
            Item::Impl(item) => &item.attrs,
            Item::Macro(item) => &item.attrs,
            Item::Mod(item) => &item.attrs,
            Item::Static(item) => &item.attrs,
            Item::Struct(item) => &item.attrs,
            Item::Trait(item) => &item.attrs,
            Item::TraitAlias(item) => &item.attrs,
            Item::Type(item) => &item.attrs,
            Item::Union(item) => &item.attrs,
            Item::Use(item) => &item.attrs,
            _ => &[],
        }
    }
}

/// An item's attribute list.
#[ext(SliceExt)]
pub(super) impl [Attribute] {
    /// Whether one of the attributes is `#[test]`, `#[tokio::test]`, `#[cfg(test)]` or a
    /// `#[cfg(all(…))]` that requires `test`.
    fn marks_test(&self) -> bool {
        self.iter().any(|attribute| {
            let path = attribute.path().joined();
            path == "test"
                || path.ends_with("::test")
                || (path == "cfg"
                    && attribute
                        .parse_args::<syn::Meta>()
                        .is_ok_and(|condition| condition.requires_test()))
        })
    }

    /// The last segment of each trait the attributes derive.
    fn derives(&self) -> Vec<String> {
        self.iter()
            .filter(|attribute| attribute.path().is_ident("derive"))
            .filter_map(|attribute| {
                attribute
                    .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
                    .ok()
            })
            .flatten()
            .filter_map(|path| {
                path.segments
                    .last()
                    .map(|segment| segment.ident.to_string())
            })
            .collect()
    }
}

/// `cfg` conditions.
#[ext(MetaExt)]
impl syn::Meta {
    /// Whether the condition holds only when compiling tests: `test`, or `all(…)` with a
    /// condition that does.
    fn requires_test(&self) -> bool {
        match self {
            syn::Meta::Path(path) => path.is_ident("test"),
            syn::Meta::List(list) if list.path.is_ident("all") => list
                .parse_args_with(Punctuated::<syn::Meta, Token![,]>::parse_terminated)
                .is_ok_and(|conditions| conditions.iter().any(MetaExt::requires_test)),
            _ => false,
        }
    }
}

/// Expressions as the SQL rule reads them.
#[ext(ExprExt)]
impl Expr {
    /// Whether the expression is a `format!` string, borrowed or not.
    fn is_formatted(&self) -> bool {
        match self {
            Expr::Macro(call) => call
                .mac
                .path
                .segments
                .last()
                .is_some_and(|last| last.ident == "format"),
            Expr::Reference(reference) => reference.expr.is_formatted(),
            Expr::Paren(inner) => inner.expr.is_formatted(),
            Expr::Group(inner) => inner.expr.is_formatted(),
            _ => false,
        }
    }
}

use tokens::TokenStreamExt;

/// Type names as extension-trait names use them, and the syntax of Rust text.
#[ext(StrExt)]
pub(super) impl str {
    /// The text with its first letter in upper case: `str` gives `Str`.
    fn capitalised(&self) -> String {
        let mut characters = self.chars();
        characters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(characters).collect()
        })
    }

    /// The syntax of a Rust file, accepting easy-ext's `pub(crate) impl str { … }`.
    ///
    /// That is not Rust grammar until the macro removes the visibility, and syn rejects it, so
    /// the visibility is dropped from the tokens before they are parsed. Spans stay those of the
    /// file.
    fn syntax(&self) -> syn::Result<syn::File> {
        let text = self.strip_prefix('\u{feff}').unwrap_or(self);
        let text = match text.strip_prefix("#!") {
            // A shebang line, left empty so the lines after it keep their numbers.
            Some(rest) if !rest.is_inner_attribute() => {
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
        self.parse::<TokenStream>().is_ok_and(|tokens| {
            matches!(
                tokens.into_iter().next(),
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket
            )
        })
    }
}

/// Tokens as a file's syntax rewrites them.
mod tokens {
    use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

    use easy_ext::ext;

    #[ext(TokenStreamExt)]
    pub(super) impl TokenStream {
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
}

/// Standard containers whose extension may be named for what they hold.
const CONTAINERS: [&str; 6] = ["Option", "Result", "Vec", "Box", "Rc", "Arc"];

/// Implementing types, as extension-trait names name them.
#[ext(TypeExt)]
impl Type {
    /// The names an extension of this type may take.
    fn extension_names(&self) -> Vec<String> {
        match self {
            Type::Slice(_) => vec!["Slice".to_owned()],
            Type::Path(path) => {
                let Some(last) = path.path.segments.last() else {
                    return Vec::new();
                };
                let mut names = vec![last.ident.to_string().capitalised()];
                if CONTAINERS.contains(&last.ident.to_string().as_str())
                    && let syn::PathArguments::AngleBracketed(arguments) = &last.arguments
                {
                    for argument in &arguments.args {
                        if let syn::GenericArgument::Type(inner) = argument {
                            names.extend(inner.extension_names());
                        }
                    }
                }
                names
            }
            Type::Reference(reference) => reference.elem.extension_names(),
            Type::Paren(inner) => inner.elem.extension_names(),
            _ => Vec::new(),
        }
    }
}

#[derive(Default)]
struct Scanner {
    scan: Scan,
    /// How many enclosing items are compiled only for tests.
    tests: usize,
    /// The inline modules being visited, outermost first.
    inline: Vec<String>,
}

impl Scanner {
    fn located<T>(&self, value: T, span: Span) -> Located<T> {
        Located {
            value,
            line: span.line(),
            in_test: self.tests > 0,
        }
    }

    fn within_tests(&mut self, attributes: &[Attribute], visit: impl FnOnce(&mut Self)) {
        let test = attributes.marks_test();
        self.tests += usize::from(test);
        visit(self);
        self.tests -= usize::from(test);
    }

    fn use_paths(&mut self, prefix: &str, tree: &UseTree) {
        let join = |name: &Ident| {
            if prefix.is_empty() {
                name.to_string()
            } else {
                format!("{prefix}::{name}")
            }
        };
        match tree {
            UseTree::Path(path) => self.use_paths(&join(&path.ident), &path.tree),
            UseTree::Name(name) if name.ident == "self" => {
                let located = self.located(ItemPath(prefix.to_owned()), name.ident.span());
                self.scan.imports.push(located);
            }
            UseTree::Name(name) => {
                let located = self.located(ItemPath(join(&name.ident)), name.ident.span());
                self.scan.imports.push(located);
            }
            UseTree::Rename(rename) => {
                let located = self.located(ItemPath(join(&rename.ident)), rename.ident.span());
                self.scan.imports.push(located);
            }
            UseTree::Glob(glob) => {
                let located = self.located(ItemPath(prefix.to_owned()), glob.star_token.span);
                self.scan.imports.push(located);
            }
            UseTree::Group(group) => {
                for tree in &group.items {
                    self.use_paths(prefix, tree);
                }
            }
        }
    }

    fn methods(&self, item: &ItemImpl) -> Vec<Located<Method>> {
        item.items
            .iter()
            .filter_map(|member| match member {
                syn::ImplItem::Fn(function) => Some(function),
                _ => None,
            })
            .map(|function| {
                let receiver = match function.sig.receiver() {
                    None => Receiver::Missing,
                    Some(receiver) => match &receiver.kind {
                        ReceiverKind::Reference(..) => Receiver::Borrowed,
                        ReceiverKind::Typed(_, ty) if matches!(**ty, Type::Reference(_)) => {
                            Receiver::Borrowed
                        }
                        _ => Receiver::Owned,
                    },
                };
                let method = Method {
                    name: function.sig.ident.to_string(),
                    receiver,
                    inputs: function.sig.inputs.len(),
                };
                self.located(method, function.sig.ident.span())
            })
            .collect()
    }
}

impl<'ast> Visit<'ast> for Scanner {
    fn visit_item(&mut self, item: &'ast Item) {
        self.within_tests(item.attributes(), |scanner| {
            visit::visit_item(scanner, item);
        });
    }

    fn visit_impl_item_fn(&mut self, function: &'ast ImplItemFn) {
        self.within_tests(&function.attrs, |scanner| {
            visit::visit_impl_item_fn(scanner, function);
        });
    }

    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        let exposure = match item.vis {
            Visibility::Inherited => None,
            Visibility::Public(_) => Some(Exposure::Public),
            Visibility::Restricted(_) => Some(Exposure::Restricted),
        };
        if let Some(exposure) = exposure {
            let value = ReExport {
                exposure,
                nested: !self.inline.is_empty(),
            };
            let located = self.located(value, item.use_token.span);
            self.scan.re_exports.push(located);
        }
        self.use_paths("", &item.tree);
    }

    fn visit_path(&mut self, path: &'ast Path) {
        let located = self.located(ItemPath(path.joined()), path.span());
        self.scan.paths.push(located);
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, call: &'ast syn::Macro) {
        let value = MacroCall {
            path: call.path.joined(),
            has_arguments: !call.tokens.is_empty(),
        };
        let located = self.located(value, call.path.span());
        self.scan.macros.push(located);
        // Arguments such as `format!("{}", Utc::now())` are expressions the rules must see.
        if let Ok(arguments) =
            call.parse_body_with(Punctuated::<syn::Expr, Token![,]>::parse_terminated)
        {
            for argument in &arguments {
                self.visit_expr(argument);
            }
        }
        visit::visit_macro(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(callee) = &*call.func
            && callee
                .path
                .segments
                .last()
                .is_some_and(|last| last.ident == "sql_query")
            && call.args.first().is_some_and(Expr::is_formatted)
        {
            let located = self.located(ItemPath(callee.path.joined()), call.func.span());
            self.scan.formatted_queries.push(located);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
        let boxed = path.path.segments.last().and_then(|last| {
            let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
                return None;
            };
            let first = arguments.args.first()?;
            match first {
                syn::GenericArgument::Type(Type::TraitObject(object)) if last.ident == "Box" => {
                    Some(object)
                }
                syn::GenericArgument::Type(Type::Paren(inner)) if last.ident == "Box" => {
                    match &*inner.elem {
                        Type::TraitObject(object) => Some(object),
                        _ => None,
                    }
                }
                _ => None,
            }
        });
        if let Some(object) = boxed {
            let bounds = object
                .bounds
                .iter()
                .filter_map(|bound| match bound {
                    syn::TypeParamBound::Trait(bound) => Some(bound.path.joined()),
                    _ => None,
                })
                .collect();
            let located = self.located(bounds, object.span());
            self.scan.boxed_objects.push(located);
        }
        visit::visit_type_path(self, path);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let value = TypeItem {
            name: item.ident.to_string(),
            derives: item.attrs.derives(),
        };
        let located = self.located(value, item.ident.span());
        self.scan.types.push(located);
        visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let value = TypeItem {
            name: item.ident.to_string(),
            derives: item.attrs.derives(),
        };
        let located = self.located(value, item.ident.span());
        self.scan.types.push(located);
        visit::visit_item_enum(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast ItemImpl) {
        let extension = item
            .attrs
            .iter()
            .find(|attribute| matches!(attribute.path().joined().as_str(), "ext" | "easy_ext::ext"))
            .map(|attribute| Extension {
                name: attribute
                    .parse_args_with(|input: ParseStream<'_>| {
                        input.parse::<Visibility>()?;
                        input.parse::<Ident>()
                    })
                    .ok()
                    .map(|name| name.to_string()),
                line: attribute.span().line(),
            });
        let outer = match &*item.self_ty {
            Type::Path(path) => path
                .path
                .segments
                .last()
                .map_or_default(|segment| segment.ident.to_string()),
            _ => String::new(),
        };
        let value = Impl {
            trait_path: item.trait_.as_ref().map(|(path, _)| path.joined()),
            outer,
            names: item.self_ty.extension_names(),
            extension,
            methods: self.methods(item),
        };
        let located = self.located(value, item.impl_token.span);
        self.scan.impls.push(located);
        visit::visit_item_impl(self, item);
    }

    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if attribute.path().is_ident("error") {
            let message = attribute.parse_args_with(|input: ParseStream<'_>| {
                let message: LitStr = input.parse()?;
                input.parse::<TokenStream>()?;
                Ok(message.value())
            });
            if let Ok(message) = message {
                let located = self.located(message, attribute.span());
                self.scan.error_messages.push(located);
            }
        }
        visit::visit_attribute(self, attribute);
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        let path = item
            .attrs
            .iter()
            .find(|attribute| attribute.path().is_ident("path"))
            .and_then(|attribute| match &attribute.meta {
                syn::Meta::NameValue(pair) => match &pair.value {
                    syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(path),
                        ..
                    }) => Some(path.value()),
                    _ => None,
                },
                _ => None,
            });
        let value = Module {
            name: item.ident.to_string(),
            inline: self.inline.clone(),
            has_body: item.content.is_some(),
            path,
        };
        let located = self.located(value, item.ident.span());
        self.scan.modules.push(located);
        self.inline.push(item.ident.to_string());
        visit::visit_item_mod(self, item);
        self.inline.pop();
    }
}
