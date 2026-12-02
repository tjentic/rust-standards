use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Component, Path, PathBuf},
};

use cargo_toml::{Dependency, DepsSet, LintLevel};
use easy_ext::ext;
use serde::Deserialize;

use crate::domain::{
    package::{
        Channel, Clippy, Document, GitDependency, Level, Lint, Lints, Manifest, Minor, Package,
        Revision, Toolchain,
    },
    project::Project,
    source::{Crate, Declaration, Source},
};

/// A project's folder on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    root: PathBuf,
}

/// Why a folder can't be checked.
#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("cannot open {}", .path.display())]
    Missing {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} is not a directory", .0.display())]
    NotADirectory(PathBuf),
}

/// Why a project's files can't be read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("cannot list the project's files")]
    List(#[source] ignore::Error),
    #[error("cannot read {}", .path.display())]
    File {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot read the Cargo manifest {}", .path.display())]
    Manifest {
        path: PathBuf,
        #[source]
        source: cargo_toml::Error,
    },
    #[error("cannot read the settings in {}", .path.display())]
    Settings {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("cannot parse the Rust in {}", .path.display())]
    Rust {
        path: PathBuf,
        #[source]
        source: syn::Error,
    },
}

/// `rust-toolchain.toml`.
#[derive(Deserialize)]
struct ToolchainFile {
    #[serde(default)]
    toolchain: ToolchainTable,
}

#[derive(Deserialize, Default)]
struct ToolchainTable {
    channel: Option<String>,
    #[serde(default)]
    components: Vec<String>,
    profile: Option<String>,
}

/// `clippy.toml`, of which only one setting matters here.
#[derive(Deserialize)]
struct ClippyFile {
    #[serde(rename = "allow-unwrap-in-tests")]
    allow_unwrap_in_tests: Option<bool>,
}

/// The project's files, relative to its root.
struct Files(BTreeSet<PathBuf>);

impl Files {
    fn contains(&self, path: &Path) -> bool {
        self.0.contains(path)
    }

    /// The first of `names` in `folder` or the nearest folder above it.
    fn nearest(&self, folder: &Path, names: &[&str]) -> Option<PathBuf> {
        folder.ancestors().find_map(|parent| {
            names
                .iter()
                .map(|name| parent.join(name))
                .find(|path| self.contains(path))
        })
    }

    fn manifests(&self) -> impl Iterator<Item = &PathBuf> {
        self.0.iter().filter(|path| path.ends_with("Cargo.toml"))
    }

    /// The `.rs` files under `folder`.
    fn rust_under<'a>(&'a self, folder: &'a Path) -> impl Iterator<Item = &'a PathBuf> {
        self.0.iter().filter(move |path| {
            path.starts_with(folder) && path.extension().is_some_and(|extension| extension == "rs")
        })
    }
}

/// A file in a crate's module tree, waiting to be read.
struct Pending {
    path: PathBuf,
    module: Vec<String>,
    test_only: bool,
    /// The file's child modules live in its own folder, as a crate root's or `mod.rs`'s do.
    owns_folder: bool,
}

/// Paths written in Rust source, such as a `#[path]` attribute's.
#[ext(PathExt)]
impl Path {
    /// The path with `.` and `..` folded away, as a key into the project's files.
    fn folded(&self) -> PathBuf {
        let mut folded = PathBuf::new();
        for component in self.components() {
            match component {
                Component::ParentDir => {
                    folded.pop();
                }
                Component::Normal(name) => folded.push(name),
                _ => {}
            }
        }
        folded
    }
}

impl Pending {
    /// Where the module `declaration` names in this file lives, if the file exists, and whether
    /// that file owns its folder.
    fn child(&self, files: &Files, declaration: &Declaration) -> Option<(PathBuf, bool)> {
        let folder = self.path.parent().unwrap_or(Path::new(""));
        let mut base = if self.owns_folder {
            folder.to_path_buf()
        } else {
            folder.join(self.path.file_stem().unwrap_or_default())
        };
        if let Some(path) = &declaration.path {
            let written = if declaration.inline.is_empty() {
                folder.join(path)
            } else {
                base.extend(&declaration.inline);
                base.join(path)
            };
            let path = written.folded();
            return files.contains(&path).then_some((path, true));
        }
        base.extend(&declaration.inline);
        let file = base.join(format!("{}.rs", declaration.name));
        let module_rs = base.join(&declaration.name).join("mod.rs");
        if files.contains(&file) {
            Some((file, false))
        } else {
            files.contains(&module_rs).then_some((module_rs, true))
        }
    }
}

impl Checkout {
    /// The project at `root`, which must be a folder.
    pub fn open(root: &Path) -> Result<Self, OpenError> {
        let root = root.canonicalize().map_err(|source| OpenError::Missing {
            path: root.to_path_buf(),
            source,
        })?;
        if !root.is_dir() {
            return Err(OpenError::NotADirectory(root));
        }
        Ok(Self { root })
    }

    /// The project's manifests, packages and the source files of their crates.
    pub fn read(&self) -> Result<Project, ReadError> {
        let files = self.files()?;
        let mut cargo = BTreeMap::new();
        let mut manifests = Vec::new();
        for path in files.manifests() {
            let folder = path.parent().unwrap_or(Path::new("")).to_path_buf();
            let file = self.document(path)?;
            manifests.push(Manifest {
                // As written, so each dependency is reported where it is declared.
                git_dependencies: cargo_toml::Manifest::from_str(file.text())
                    .map_err(|source| ReadError::Manifest {
                        path: path.clone(),
                        source,
                    })?
                    .git_dependencies(),
                file: file.clone(),
            });
            cargo.insert(folder, (file, self.manifest(path)?));
        }
        let mut packages = Vec::new();
        let mut sources = Vec::new();
        for (folder, (file, manifest)) in &cargo {
            let Some(package) = &manifest.package else {
                continue;
            };
            let workspace = folder.ancestors().find(|root| {
                cargo
                    .get(*root)
                    .and_then(|(_, manifest)| manifest.workspace.as_ref())
                    .is_some_and(|workspace| workspace.includes(root, folder))
            });
            let application = !manifest.bin.is_empty();
            packages.push(Package {
                manifest: file.clone(),
                name: package.name.clone(),
                application,
                workspace: workspace.map(Path::to_path_buf),
                edition: package
                    .edition
                    .get()
                    .ok()
                    .map(|edition| (*edition as u16).to_string()),
                rust_version: package
                    .rust_version
                    .as_ref()
                    .and_then(|version| version.get().ok())
                    .and_then(|version| Minor::from_rust_version(version)),
                dependencies: manifest.dependencies.keys().cloned().collect(),
                lints: manifest.lint_settings(),
                toolchain: self.toolchain(&files, folder)?,
                clippy: self.clippy(&files, folder)?,
                tests: files.rust_under(&folder.join("tests")).cloned().collect(),
            });
            sources.extend(self.sources(&files, folder, manifest, application)?);
        }
        Ok(Project::new(manifests, packages, sources))
    }

    /// The files Git tracks or would track, or every file outside Git, without Git's own folder,
    /// Cargo's build output and checkouts nested inside this one. Hidden files count, so that
    /// `.clippy.toml` is found.
    fn files(&self) -> Result<Files, ReadError> {
        let mut files = BTreeSet::new();
        let walk = ignore::WalkBuilder::new(&self.root)
            .hidden(false)
            .filter_entry(|entry| {
                let name = entry.file_name();
                let build_output = name == "target"
                    && entry
                        .path()
                        .parent()
                        .is_some_and(|parent| parent.join("Cargo.toml").is_file());
                // Another checkout inside this one, such as a Git worktree, is its own project.
                let nested_checkout = entry.depth() > 0 && entry.path().join(".git").exists();
                name != ".git" && !build_output && !nested_checkout
            })
            .build();
        for entry in walk {
            let entry = entry.map_err(ReadError::List)?;
            if entry.file_type().is_some_and(|kind| kind.is_file()) {
                let relative = entry
                    .path()
                    .strip_prefix(&self.root)
                    .expect("the walk stays inside the root it starts from");
                files.insert(relative.to_path_buf());
            }
        }
        Ok(Files(files))
    }

    fn text(&self, path: &Path) -> Result<String, ReadError> {
        fs::read_to_string(self.root.join(path)).map_err(|source| ReadError::File {
            path: path.to_path_buf(),
            source,
        })
    }

    fn document(&self, path: &Path) -> Result<Document, ReadError> {
        Ok(Document::new(path.to_path_buf(), self.text(path)?))
    }

    /// The manifest with workspace inheritance resolved and targets discovered.
    fn manifest(&self, path: &Path) -> Result<cargo_toml::Manifest, ReadError> {
        cargo_toml::Manifest::from_path(self.root.join(path)).map_err(|source| {
            ReadError::Manifest {
                path: path.to_path_buf(),
                source,
            }
        })
    }

    fn settings<T: for<'de> Deserialize<'de>>(&self, path: &Path) -> Result<T, ReadError> {
        toml::from_str(&self.text(path)?).map_err(|source| ReadError::Settings {
            path: path.to_path_buf(),
            source,
        })
    }

    fn toolchain(&self, files: &Files, folder: &Path) -> Result<Option<Toolchain>, ReadError> {
        let Some(path) = files.nearest(folder, &["rust-toolchain.toml"]) else {
            return Ok(None);
        };
        let settings: ToolchainFile = self.settings(&path)?;
        Ok(Some(Toolchain {
            file: self.document(&path)?,
            channel: settings
                .toolchain
                .channel
                .as_deref()
                .map(Channel::from_name),
            components: settings.toolchain.components,
            profile: settings.toolchain.profile,
        }))
    }

    fn clippy(&self, files: &Files, folder: &Path) -> Result<Option<Clippy>, ReadError> {
        let Some(path) = files.nearest(folder, &["clippy.toml", ".clippy.toml"]) else {
            return Ok(None);
        };
        let settings: ClippyFile = self.settings(&path)?;
        Ok(Some(Clippy {
            file: path,
            allows_unwrap_in_tests: settings.allow_unwrap_in_tests == Some(true),
        }))
    }

    /// Every file reachable through `mod` declarations from the package's library, binaries
    /// and integration tests.
    fn sources(
        &self,
        files: &Files,
        folder: &Path,
        manifest: &cargo_toml::Manifest,
        application: bool,
    ) -> Result<Vec<Source>, ReadError> {
        let target = |path: &Option<String>| path.as_deref().map(|path| folder.join(path));
        let mut starts: Vec<(PathBuf, Crate)> = Vec::new();
        let library = manifest
            .lib
            .as_ref()
            .and_then(|product| target(&product.path))
            .unwrap_or_else(|| folder.join("src/lib.rs"));
        starts.push((library, Crate::Library));
        starts.extend(
            manifest
                .bin
                .iter()
                .filter_map(|product| target(&product.path))
                .map(|path| (path, Crate::Binary)),
        );
        starts.extend(
            manifest
                .test
                .iter()
                .filter_map(|product| target(&product.path))
                .map(|path| (path, Crate::Test)),
        );
        starts.retain(|(path, _)| files.contains(path));

        let mut found = Vec::new();
        for (start, kind) in starts {
            let mut pending = vec![Pending {
                path: start,
                module: Vec::new(),
                test_only: kind == Crate::Test,
                owns_folder: true,
            }];
            let mut seen = BTreeSet::new();
            while let Some(file) = pending.pop() {
                if !seen.insert(file.path.clone()) {
                    continue;
                }
                let text = self.text(&file.path)?;
                let syntax = syn::parse_file(&text).map_err(|source| ReadError::Rust {
                    path: file.path.clone(),
                    source,
                })?;
                let source = Source::new(
                    file.path.clone(),
                    kind,
                    file.module.clone(),
                    file.test_only,
                    application,
                    syntax,
                );
                for declaration in source.declarations() {
                    if let Some((path, owns_folder)) = file.child(files, &declaration) {
                        let mut module = file.module.clone();
                        module.extend(declaration.inline.iter().cloned());
                        module.push(declaration.name.clone());
                        pending.push(Pending {
                            path,
                            module,
                            test_only: file.test_only || declaration.test_only,
                            owns_folder,
                        });
                    }
                }
                found.push(source);
            }
        }
        Ok(found)
    }
}

/// A `[workspace]` table's membership.
#[ext(WorkspaceExt)]
impl cargo_toml::Workspace {
    /// Whether the workspace rooted at `root` has the package in `folder` as a member: the root
    /// package itself, or one its `members` globs match and its `exclude` paths do not.
    fn includes(&self, root: &Path, folder: &Path) -> bool {
        if root == folder {
            return true;
        }
        let Ok(relative) = folder.strip_prefix(root) else {
            return false;
        };
        let excluded = self.exclude.iter().any(|path| relative.starts_with(path));
        let member = self.members.iter().any(|pattern| {
            globset::GlobBuilder::new(pattern)
                .literal_separator(true)
                .build()
                .is_ok_and(|glob| glob.compile_matcher().is_match(relative))
        });
        member && !excluded
    }
}

/// What a Cargo manifest says about the rules' subjects.
#[ext(ManifestExt)]
impl cargo_toml::Manifest {
    /// Every dependency the manifest fetches from Git, in any table, patches included.
    fn git_dependencies(&self) -> Vec<GitDependency> {
        let mut tables: Vec<&DepsSet> = vec![
            &self.dependencies,
            &self.dev_dependencies,
            &self.build_dependencies,
        ];
        for target in self.target.values() {
            tables.extend([
                &target.dependencies,
                &target.dev_dependencies,
                &target.build_dependencies,
            ]);
        }
        if let Some(workspace) = &self.workspace {
            tables.push(&workspace.dependencies);
        }
        tables.extend(self.patch.values());
        tables
            .into_iter()
            .flatten()
            .filter_map(|(name, dependency)| match dependency {
                Dependency::Detailed(detail) => {
                    detail.git.as_ref().map(|repository| GitDependency {
                        name: name.clone(),
                        repository: repository.clone(),
                        rev: detail.rev.clone().map(Revision::new),
                    })
                }
                _ => None,
            })
            .collect()
    }

    /// The lint table, after workspace inheritance.
    fn lint_settings(&self) -> Lints {
        let Ok(groups) = self.lints.get() else {
            return Lints::new();
        };
        groups
            .iter()
            .flat_map(|(tool, lints)| {
                lints.iter().map(move |(name, lint)| {
                    let level = match lint.level {
                        LintLevel::Allow => Level::Allow,
                        LintLevel::Warn | LintLevel::ForceWarn => Level::Warn,
                        LintLevel::Deny => Level::Deny,
                        LintLevel::Forbid => Level::Forbid,
                    };
                    (
                        (tool.clone(), name.clone()),
                        Lint {
                            level,
                            priority: lint.priority,
                        },
                    )
                })
            })
            .collect()
    }
}
