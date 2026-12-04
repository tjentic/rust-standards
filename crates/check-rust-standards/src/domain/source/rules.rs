use std::collections::{BTreeSet, HashMap};

use syn::{Item, spanned::Spanned};

use super::{
    Crate, Source,
    scan::{Exposure, ItemPath, Receiver, SliceExt, SpanExt},
};
use crate::domain::diagnostic::{Diagnostic, Rule};

const DEREF_TRAITS: [&str; 4] = ["Deref", "DerefMut", "std::ops::Deref", "std::ops::DerefMut"];
const BUCKET_MODULES: [&str; 4] = ["shared", "common", "application", "infrastructure"];
/// Values the I/O modules define that a domain may hold, such as an error a port returns.
const IO_VALUES: [&str; 4] = [
    "std::io::Error",
    "std::io::ErrorKind",
    "std::io::Result",
    "std::process::ExitCode",
];
/// Owned types, each with the borrowed form an extension should extend instead.
const OWNED_FORMS: [(&str, &str); 5] = [
    ("String", "str"),
    ("PathBuf", "Path"),
    ("Vec", "[T]"),
    ("OsString", "OsStr"),
    ("CString", "CStr"),
];
/// The imports that bring Diesel's `sql_query` into scope as a bare name.
const DIESEL_SQL_QUERY_SCOPES: [&str; 4] = [
    "diesel",
    "diesel::sql_query",
    "diesel::dsl",
    "diesel::dsl::sql_query",
];
const GETTER_EXCEPTIONS: [&str; 3] = ["get_mut", "get_unchecked", "get_unchecked_mut"];
const IO_MODULES: [&str; 6] = [
    "std::fs",
    "std::net",
    "std::process",
    "std::io",
    "std::env",
    "std::os",
];
/// Crates whose purpose is I/O: files, processes, networks, databases and terminals.
const IO_CRATES: [&str; 30] = [
    "async_std",
    "atomic_write_file",
    "crossterm",
    "diesel",
    "directories",
    "dirs",
    "file_id",
    "git2",
    "gix",
    "hyper",
    "libsqlite3_sys",
    "mio",
    "mongodb",
    "notify",
    "postgres",
    "ratatui",
    "redis",
    "reqwest",
    "rusqlite",
    "sea_orm",
    "smol",
    "sqlx",
    "sysinfo",
    "tempfile",
    "termion",
    "tokio",
    "tokio_postgres",
    "ureq",
    "wait_timeout",
    "walkdir",
];
/// Types whose `now` reads the clock. jiff's `Timestamp` and `Zoned` count only by their full
/// path, since a domain may name its own `Timestamp`.
const CLOCKS: [&str; 7] = [
    "SystemTime",
    "Instant",
    "Utc",
    "Local",
    "OffsetDateTime",
    "jiff::Timestamp",
    "jiff::Zoned",
];
const PRINT_MACROS: [&str; 5] = ["print", "println", "eprint", "eprintln", "dbg"];
const MESSAGE_PUNCTUATION: [char; 6] = ['.', '!', '?', ';', ':', ','];

impl ItemPath {
    /// Whether the path names the standard `Error` trait.
    fn is_error_trait(&self) -> bool {
        matches!(
            self.as_str(),
            "Error" | "error::Error" | "std::error::Error" | "core::error::Error"
        )
    }

    /// The path with its first segment replaced by the full path a `use` gave it, if any.
    fn resolved(&self, imports: &HashMap<&str, &str>) -> ItemPath {
        let path = self.as_str();
        let (first, rest) = path.split_once("::").unwrap_or((path, ""));
        match imports.get(first) {
            Some(full) if rest.is_empty() => ItemPath(full.to_string()),
            Some(full) => ItemPath(format!("{full}::{rest}")),
            None => self.clone(),
        }
    }

    /// Why the domain may not name this path, if it may not. `imported` says whether a `use`
    /// names it, so that importing an I/O module for one of its values is allowed.
    fn domain_breach(&self, imported: bool) -> Option<String> {
        let path = self.as_str();
        let segments: Vec<&str> = path.split("::").collect();
        let last = segments.last().copied().unwrap_or_default();
        let module = segments
            .get(1)
            .filter(|name| name.starts_with(|first: char| first.is_ascii_lowercase()));
        if segments[0] == "crate"
            && let Some(module) = module.filter(|name| **name != "domain")
        {
            return Some(format!(
                "the domain imports no adapter module (crate::{module})"
            ));
        }
        let io_module = IO_MODULES
            .iter()
            .find(|module| path == **module || path.starts_with(&format!("{module}::")));
        let value = IO_VALUES
            .iter()
            .any(|value| path == *value || path.starts_with(&format!("{value}::")));
        // `use std::io;` is allowed for `io::Error`; each path through it is checked on its own.
        let module_import = imported
            && io_module.is_some_and(|module| {
                path == *module
                    && IO_VALUES
                        .iter()
                        .any(|value| value.starts_with(&format!("{module}::")))
            });
        if (io_module.is_some() && !value && !module_import) || IO_CRATES.contains(&segments[0]) {
            return Some(format!("the domain does no I/O ({path})"));
        }
        if segments[0].starts_with("serde") {
            return Some("domain types derive no serde traits; convert at the adapter".to_owned());
        }
        if segments.len() >= 2 && matches!(last, "now" | "now_utc" | "now_local") {
            let owner = segments[..segments.len() - 1].join("::");
            if CLOCKS
                .iter()
                .any(|clock| owner == *clock || owner.ends_with(&format!("::{clock}")))
            {
                return Some("read the clock at the entry point and pass the time in".to_owned());
            }
        }
        if matches!(last, "Rc" | "RefCell") {
            return Some("hold other aggregates by ID, not through Rc or RefCell".to_owned());
        }
        None
    }
}

impl Source {
    fn at(&self, line: usize, rule: Rule, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(&self.path, line, rule, message)
    }

    fn in_tests(&self) -> bool {
        self.test_only || self.crate_kind == Crate::Test
    }

    /// An application re-exports nothing; a library re-exports only at its crate root.
    pub(super) fn re_exports(&self) -> Vec<Diagnostic> {
        if self.crate_kind == Crate::Test {
            return Vec::new();
        }
        self.scan
            .re_exports
            .iter()
            .filter_map(|used| {
                if self.application {
                    Some(self.at(
                        used.line,
                        Rule::ReExport,
                        "an application re-exports nothing; import the item by its own path",
                    ))
                } else if used.value.exposure == Exposure::Public
                    && (!self.is_crate_root() || used.value.nested)
                {
                    Some(self.at(
                        used.line,
                        Rule::ReExport,
                        "re-export a library's API only at the crate root",
                    ))
                } else {
                    None
                }
            })
            .collect()
    }

    /// A binary's root holds only imports, module declarations, `main` and the one `run`
    /// function `main` may call.
    pub(super) fn thin_main(&self) -> Vec<Diagnostic> {
        if self.crate_kind != Crate::Binary || !self.is_crate_root() {
            return Vec::new();
        }
        self.items
            .iter()
            .filter(|item| match item {
                Item::Use(_) | Item::ExternCrate(_) => false,
                Item::Mod(module) => module.content.is_some(),
                Item::Fn(function) => {
                    !matches!(function.sig.ident.to_string().as_str(), "main" | "run")
                }
                _ => true,
            })
            .map(|item| {
                self.at(
                    item.span().line(),
                    Rule::ThinMain,
                    "keep main.rs thin; move this into the library",
                )
            })
            .collect()
    }

    /// `anyhow` stays at the binary's top level: the binary itself and, in an application,
    /// the command dispatch in its `cli` module.
    pub(super) fn anyhow_at_edge(&self) -> Vec<Diagnostic> {
        let dispatch = self.application && self.module.first().is_some_and(|name| name == "cli");
        if self.crate_kind != Crate::Library || dispatch {
            return Vec::new();
        }
        let lines: BTreeSet<usize> = self
            .scan
            .imports
            .iter()
            .chain(&self.scan.paths)
            .filter(|path| {
                let path = path.value.as_str();
                path == "anyhow" || path.starts_with("anyhow::")
            })
            .map(|path| path.line)
            .chain(
                self.scan
                    .macros
                    .iter()
                    .filter(|call| call.value.path.starts_with("anyhow"))
                    .map(|call| call.line),
            )
            .collect();
        lines
            .into_iter()
            .map(|line| {
                self.at(
                    line,
                    Rule::AnyhowAtEdge,
                    "use anyhow only at the binary's top level: main or the cli module",
                )
            })
            .collect()
    }

    /// Each error type derives `thiserror::Error` with a message that ends without punctuation.
    pub(super) fn error_types(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        for item in &self.scan.types {
            if item.value.name.ends_with("Error")
                && !item.value.derives.iter().any(|name| name == "Error")
            {
                found.push(self.at(
                    item.line,
                    Rule::DerivedError,
                    format!("derive thiserror::Error for {}", item.value.name),
                ));
            }
        }
        for implementation in &self.scan.impls {
            if implementation
                .value
                .trait_path
                .as_ref()
                .is_some_and(|path| ItemPath(path.clone()).is_error_trait())
            {
                found.push(self.at(
                    implementation.line,
                    Rule::DerivedError,
                    "derive thiserror::Error instead of implementing Error by hand",
                ));
            }
        }
        for message in &self.scan.error_messages {
            if message.value.ends_with(MESSAGE_PUNCTUATION) {
                found.push(self.at(
                    message.line,
                    Rule::ErrorMessage,
                    "end an error message without punctuation",
                ));
            }
        }
        found
    }

    /// A boxed error is `Send + Sync`.
    pub(super) fn sendable_errors(&self) -> Vec<Diagnostic> {
        self.scan
            .boxed_objects
            .iter()
            .filter(|object| {
                let bounds = &object.value;
                let has = |name: &str| {
                    bounds
                        .iter()
                        .any(|bound| bound.rsplit("::").next() == Some(name))
                };
                bounds
                    .iter()
                    .any(|bound| ItemPath(bound.clone()).is_error_trait())
                    && !(has("Send") && has("Sync"))
            })
            .map(|object| {
                self.at(
                    object.line,
                    Rule::SendableError,
                    "box errors as dyn Error + Send + Sync",
                )
            })
            .collect()
    }

    /// A panic says why the state cannot occur.
    pub(super) fn reasoned_panics(&self) -> Vec<Diagnostic> {
        self.scan
            .macros
            .iter()
            .filter(|call| {
                matches!(call.value.path.as_str(), "unreachable" | "panic")
                    && !call.value.has_arguments
            })
            .map(|call| {
                self.at(
                    call.line,
                    Rule::ReasonedPanic,
                    format!(
                        r#"say why the state cannot occur: {}!("...")"#,
                        call.value.path
                    ),
                )
            })
            .collect()
    }

    /// The `domain` module does no I/O and depends on no adapter.
    pub(super) fn pure_domain(&self) -> Vec<Diagnostic> {
        if self.module.first().is_none_or(|name| name != "domain") || self.test_only {
            return Vec::new();
        }
        let imports: HashMap<&str, &str> = self
            .scan
            .imports
            .iter()
            .filter_map(|import| {
                let path = import.value.as_str();
                path.rsplit("::").next().map(|name| (name, path))
            })
            .collect();
        let named = self
            .scan
            .imports
            .iter()
            .map(|import| (import, import.value.domain_breach(true)))
            .chain(self.scan.paths.iter().map(|path| {
                let breach = path.value.resolved(&imports).domain_breach(false);
                (path, breach)
            }));
        let mut found: Vec<Diagnostic> = named
            .filter(|(path, _)| !path.in_test)
            .filter_map(|(path, breach)| {
                breach.map(|why| self.at(path.line, Rule::PureDomain, why))
            })
            .collect();
        for call in self.scan.macros.iter().filter(|call| !call.in_test) {
            if PRINT_MACROS.contains(&call.value.path.as_str()) {
                found.push(self.at(
                    call.line,
                    Rule::PureDomain,
                    format!("the domain does no I/O ({}!)", call.value.path),
                ));
            }
        }
        for item in self.scan.types.iter().filter(|item| !item.in_test) {
            if item
                .value
                .derives
                .iter()
                .any(|name| name == "Serialize" || name == "Deserialize")
            {
                found.push(self.at(
                    item.line,
                    Rule::PureDomain,
                    "domain types derive no serde traits; convert at the adapter",
                ));
            }
        }
        for implementation in self.scan.impls.iter().filter(|item| !item.in_test) {
            if implementation
                .value
                .trait_path
                .as_deref()
                .is_some_and(|path| DEREF_TRAITS.contains(&path))
            {
                found.push(self.at(
                    implementation.line,
                    Rule::PureDomain,
                    "read a value's inner value through a getter, not Deref",
                ));
            }
        }
        found
    }

    /// A module is named for the concept it holds, never as a bucket or a layer. Test support
    /// is left to review.
    pub(super) fn module_names(&self) -> Vec<Diagnostic> {
        if self.in_tests() {
            return Vec::new();
        }
        self.scan
            .modules
            .iter()
            .filter(|module| {
                !module.in_test && BUCKET_MODULES.contains(&module.value.name.as_str())
            })
            .map(|module| {
                self.at(
                    module.line,
                    Rule::ModuleName,
                    format!("name module {} for the concept it holds", module.value.name),
                )
            })
            .collect()
    }

    /// Unit tests are one inline `#[cfg(test)] mod tests` at the bottom of the file they test. A
    /// test-only module of another name in its own file, such as shared fixtures, is left to
    /// review.
    pub(super) fn unit_tests(&self) -> Vec<Diagnostic> {
        if self.crate_kind == Crate::Test {
            return Vec::new();
        }
        let last = self.items.len().saturating_sub(1);
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| match item {
                Item::Mod(module)
                    if module.attrs.marks_test()
                        && (module.content.is_some() || module.ident == "tests") =>
                {
                    Some((index, module))
                }
                _ => None,
            })
            .filter_map(|(index, module)| {
                let line = module.ident.span().line();
                if module.ident != "tests" || module.content.is_none() {
                    Some(self.at(
                        line,
                        Rule::TestLayout,
                        "write unit tests in one mod tests in the file they test",
                    ))
                } else if index == last {
                    None
                } else {
                    Some(self.at(
                        line,
                        Rule::TestLayout,
                        "put mod tests at the bottom of the file",
                    ))
                }
            })
            .collect()
    }

    /// An `#[ext]` block is named `<Type>Ext`, extends a borrowed type and borrows `self`.
    pub(super) fn extension_traits(&self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        for implementation in &self.scan.impls {
            let value = &implementation.value;
            let Some(extension) = &value.extension else {
                continue;
            };
            let expected: Vec<String> = value
                .names
                .iter()
                .map(|name| format!("{name}Ext"))
                .collect();
            match &extension.name {
                None => found.push(self.at(
                    extension.line,
                    Rule::ExtensionTrait,
                    format!(
                        "name the extension trait, such as #[ext({})]",
                        expected.first().map_or("TypeExt", String::as_str)
                    ),
                )),
                Some(name) if !expected.contains(name) => found.push(self.at(
                    extension.line,
                    Rule::ExtensionTrait,
                    format!(
                        "name the extension trait for its type: {}",
                        expected.join(" or ")
                    ),
                )),
                Some(_) => {}
            }
            if let Some((owned, borrowed)) =
                OWNED_FORMS.iter().find(|(owned, _)| *owned == value.outer)
            {
                found.push(self.at(
                    implementation.line,
                    Rule::ExtensionTrait,
                    format!("extend the borrowed form {borrowed}, not {owned}"),
                ));
            }
            for method in &value.methods {
                if method.value.receiver != Receiver::Borrowed {
                    found.push(self.at(
                        method.line,
                        Rule::ExtensionTrait,
                        format!("extension method {} borrows self", method.value.name),
                    ));
                }
            }
        }
        found
    }

    /// A getter takes no `get_` prefix.
    pub(super) fn getter_names(&self) -> Vec<Diagnostic> {
        self.scan
            .impls
            .iter()
            .filter(|implementation| implementation.value.trait_path.is_none())
            .flat_map(|implementation| &implementation.value.methods)
            .filter(|method| {
                let method = &method.value;
                method.name.starts_with("get_")
                    && !GETTER_EXCEPTIONS.contains(&method.name.as_str())
                    && method.receiver != Receiver::Missing
                    && method.inputs == 1
            })
            .map(|method| {
                self.at(
                    method.line,
                    Rule::GetterName,
                    format!(
                        "name the getter {}, without get_",
                        method.value.name.trim_start_matches("get_")
                    ),
                )
            })
            .collect()
    }

    /// Raw SQL is bound with `.bind`, never built with `format!`; a statement whose variable
    /// part cannot be bound is chosen by a `match` over string constants. Only Diesel's
    /// `sql_query` counts: `diesel::sql_query` or `diesel::dsl::sql_query`, or `sql_query` in a
    /// file that imports it.
    pub(super) fn formatted_sql(&self) -> Vec<Diagnostic> {
        let imported = self
            .scan
            .imports
            .iter()
            .any(|import| DIESEL_SQL_QUERY_SCOPES.contains(&import.value.as_str()));
        self.scan
            .formatted_queries
            .iter()
            .filter(|call| match call.value.as_str() {
                "diesel::sql_query" | "diesel::dsl::sql_query" => true,
                "sql_query" => imported,
                _ => false,
            })
            .map(|call| {
                self.at(
                    call.line,
                    Rule::FormattedSql,
                    "write the SQL as a literal and bind each value with .bind, never format!; \
                     where a part cannot be bound, such as a PRAGMA mode or table name, choose \
                     the whole statement with a match over string constants",
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn breach(path: &str) -> Option<String> {
        ItemPath(path.to_owned()).domain_breach(false)
    }

    #[test]
    fn the_domain_may_name_its_own_modules_pure_crates_and_io_values() {
        for path in [
            "crate::domain::card::Card",
            "crate::Card",
            "std::collections::HashMap",
            "chrono::DateTime",
            "std::iomux",
            "std::io::Error",
            "std::io::ErrorKind::NotFound",
            "Timestamp::now",
        ] {
            assert_eq!(breach(path), None, "{path}");
        }
        assert_eq!(ItemPath("std::io".to_owned()).domain_breach(true), None);
    }

    #[test]
    fn the_domain_may_not_name_io_adapters_or_the_clock() {
        for path in [
            "crate::sqlite::Store",
            "std::fs::read",
            "std::io::stdin",
            "tokio::spawn",
            "serde::Serialize",
            "chrono::Utc::now",
            "SystemTime::now",
            "jiff::Timestamp::now",
            "std::rc::Rc",
        ] {
            assert!(breach(path).is_some(), "{path}");
        }
    }

    #[test]
    fn a_path_resolves_through_the_import_of_its_first_segment() {
        let imports = HashMap::from([("io", "std::io")]);

        assert_eq!(
            ItemPath("io::stdin".to_owned()).resolved(&imports).as_str(),
            "std::io::stdin"
        );
        assert_eq!(
            ItemPath("fmt::Write".to_owned())
                .resolved(&imports)
                .as_str(),
            "fmt::Write"
        );
    }
}
