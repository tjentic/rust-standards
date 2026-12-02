use std::collections::BTreeSet;

use syn::{Item, spanned::Spanned};

use super::{
    Crate, Source,
    scan::{Exposure, ItemPath, Receiver, SliceExt, SpanExt},
};
use crate::domain::diagnostic::{Diagnostic, Rule};

const ERROR_TRAITS: [&str; 3] = ["Error", "std::error::Error", "core::error::Error"];
const DEREF_TRAITS: [&str; 4] = ["Deref", "DerefMut", "std::ops::Deref", "std::ops::DerefMut"];
const BUCKET_MODULES: [&str; 4] = ["shared", "common", "application", "infrastructure"];
/// Owned types, each with the borrowed form an extension should extend instead.
const OWNED_FORMS: [(&str, &str); 5] = [
    ("String", "str"),
    ("PathBuf", "Path"),
    ("Vec", "[T]"),
    ("OsString", "OsStr"),
    ("CString", "CStr"),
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
const CLOCKS: [&str; 7] = [
    "SystemTime",
    "Instant",
    "Utc",
    "Local",
    "OffsetDateTime",
    "Timestamp",
    "Zoned",
];
const PRINT_MACROS: [&str; 5] = ["print", "println", "eprint", "eprintln", "dbg"];
const MESSAGE_PUNCTUATION: [char; 6] = ['.', '!', '?', ';', ':', ','];

impl ItemPath {
    /// Why the domain may not name this path, if it may not.
    fn domain_breach(&self) -> Option<String> {
        let path = self.as_str();
        let segments: Vec<&str> = path.split("::").collect();
        let last = segments.last().copied().unwrap_or_default();
        if segments[0] == "crate" && segments.len() > 1 && segments[1] != "domain" {
            return Some(format!(
                "the domain imports no adapter module (crate::{})",
                segments[1]
            ));
        }
        let io_module = IO_MODULES
            .iter()
            .any(|module| path == *module || path.starts_with(&format!("{module}::")));
        if io_module || IO_CRATES.contains(&segments[0]) {
            return Some(format!("the domain does no I/O ({path})"));
        }
        if segments[0].starts_with("serde") {
            return Some("domain types derive no serde traits; convert at the adapter".to_owned());
        }
        if segments.len() >= 2
            && matches!(last, "now" | "now_utc" | "now_local")
            && CLOCKS.contains(&segments[segments.len() - 2])
        {
            return Some("read the clock at the entry point and pass the time in".to_owned());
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

    /// An application re-exports nothing; a library re-exports only at its crate root.
    pub(super) fn re_exports(&self) -> Vec<Diagnostic> {
        if self.crate_kind == Crate::Test {
            return Vec::new();
        }
        self.scan
            .uses
            .iter()
            .filter_map(|used| {
                if self.application {
                    Some(self.at(
                        used.line,
                        Rule::ReExport,
                        "an application re-exports nothing; import the item by its own path",
                    ))
                } else if used.value == Exposure::Public && !self.is_crate_root() {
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

    /// A binary's root holds only imports, module declarations and `main`.
    pub(super) fn thin_main(&self) -> Vec<Diagnostic> {
        if self.crate_kind != Crate::Binary || !self.is_crate_root() {
            return Vec::new();
        }
        self.items
            .iter()
            .filter(|item| match item {
                Item::Use(_) | Item::ExternCrate(_) => false,
                Item::Mod(module) => module.content.is_some(),
                Item::Fn(function) => function.sig.ident != "main",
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

    /// `anyhow` stays in the binary: a library returns its own errors.
    pub(super) fn anyhow_at_edge(&self) -> Vec<Diagnostic> {
        if self.crate_kind != Crate::Library {
            return Vec::new();
        }
        let lines: BTreeSet<usize> = self
            .scan
            .paths
            .iter()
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
                    "use anyhow only at the binary's top level",
                )
            })
            .collect()
    }

    /// Each error type derives `thiserror::Error`, with a message in house style, and boxes its
    /// sources as `Send + Sync`. A panic says why the state cannot occur.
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
                .as_deref()
                .is_some_and(|path| ERROR_TRAITS.contains(&path))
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
        for object in &self.scan.trait_objects {
            let bounds = &object.value;
            let is_error = bounds
                .iter()
                .any(|bound| ERROR_TRAITS.contains(&bound.as_str()));
            let has = |name: &str| {
                bounds
                    .iter()
                    .any(|bound| bound.rsplit("::").next() == Some(name))
            };
            if is_error && !(has("Send") && has("Sync")) {
                found.push(self.at(
                    object.line,
                    Rule::SendableError,
                    "box errors as dyn Error + Send + Sync",
                ));
            }
        }
        for call in &self.scan.macros {
            let name = call.value.path.as_str();
            if matches!(name, "unreachable" | "panic") && !call.value.has_arguments {
                found.push(self.at(
                    call.line,
                    Rule::ReasonedPanic,
                    format!(r#"say why the state cannot occur: {name}!("...")"#),
                ));
            }
        }
        found
    }

    /// The `domain` module does no I/O and depends on no adapter.
    pub(super) fn pure_domain(&self) -> Vec<Diagnostic> {
        if self.module.first().is_none_or(|name| name != "domain") || self.test_only {
            return Vec::new();
        }
        let mut found: Vec<Diagnostic> = self
            .scan
            .paths
            .iter()
            .filter(|path| !path.in_test)
            .filter_map(|path| {
                path.value
                    .domain_breach()
                    .map(|why| self.at(path.line, Rule::PureDomain, why))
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

    /// A module is named for the concept it holds, never as a bucket or a layer.
    pub(super) fn module_names(&self) -> Vec<Diagnostic> {
        self.scan
            .modules
            .iter()
            .filter(|module| BUCKET_MODULES.contains(&module.value.name.as_str()))
            .map(|module| {
                self.at(
                    module.line,
                    Rule::ModuleName,
                    format!("name module {} for the concept it holds", module.value.name),
                )
            })
            .collect()
    }

    /// Unit tests are one `#[cfg(test)] mod tests` at the bottom of the file they test.
    pub(super) fn unit_tests(&self) -> Vec<Diagnostic> {
        if self.crate_kind == Crate::Test {
            return Vec::new();
        }
        let last = self.items.len().saturating_sub(1);
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| match item {
                Item::Mod(module) if module.attrs.marks_test() => Some((index, module)),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn breach(path: &str) -> Option<String> {
        ItemPath(path.to_owned()).domain_breach()
    }

    #[test]
    fn the_domain_may_name_its_own_modules_and_pure_crates() {
        assert_eq!(breach("crate::domain::card::Card"), None);
        assert_eq!(breach("std::collections::HashMap"), None);
        assert_eq!(breach("chrono::DateTime"), None);
        assert_eq!(breach("std::iomux"), None);
    }

    #[test]
    fn the_domain_may_not_name_io_adapters_or_the_clock() {
        for path in [
            "crate::sqlite::Store",
            "std::fs::read",
            "std::io",
            "tokio::spawn",
            "serde::Serialize",
            "chrono::Utc::now",
            "SystemTime::now",
            "std::rc::Rc",
        ] {
            assert!(breach(path).is_some(), "{path}");
        }
    }
}
