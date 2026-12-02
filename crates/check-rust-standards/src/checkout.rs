use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

use cargo_toml::{Dependency, DepsSet, LintLevel, Manifest};
use easy_ext::ext;
use serde::Deserialize;

use crate::domain::{
    package::{Clippy, Document, GitDependency, Level, Lint, Lints, Package, Toolchain},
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

/// A package's crates and the files they may hold.
struct Crates<'a> {
    files: &'a BTreeSet<PathBuf>,
    roots: BTreeSet<PathBuf>,
}

impl Crates<'_> {
    /// The file holding the module `declaration` names in `parent`, if it exists.
    fn file_of(&self, parent: &Path, declaration: &Declaration) -> Option<PathBuf> {
        let folder = parent.parent().unwrap_or(Path::new(""));
        let candidates = if let Some(path) = &declaration.path {
            vec![folder.join(path)]
        } else {
            let owns_folder = parent.file_name().is_some_and(|name| name == "mod.rs")
                || self.roots.contains(parent);
            let mut base = if owns_folder {
                folder.to_path_buf()
            } else {
                folder.join(parent.file_stem().unwrap_or_default())
            };
            base.extend(&declaration.inline);
            vec![
                base.join(format!("{}.rs", declaration.name)),
                base.join(&declaration.name).join("mod.rs"),
            ]
        };
        candidates
            .into_iter()
            .find(|path| self.files.contains(path))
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

    /// The project's packages and the source files of their crates.
    pub fn read(&self) -> Result<Project, ReadError> {
        let files = self.files()?;
        let mut manifests = BTreeMap::new();
        for path in files.iter().filter(|path| path.ends_with("Cargo.toml")) {
            let folder = path.parent().unwrap_or(Path::new("")).to_path_buf();
            manifests.insert(folder, (self.document(path)?, self.manifest(path)?));
        }
        // Each package's workspace root, if it is in a workspace.
        let workspaces: BTreeMap<&PathBuf, Option<&Path>> = manifests
            .keys()
            .map(|folder| {
                let root = folder.ancestors().find(|parent| {
                    manifests
                        .get(*parent)
                        .is_some_and(|(_, manifest)| manifest.workspace.is_some())
                });
                (folder, root)
            })
            .collect();
        let pinned_workspaces: BTreeSet<&Path> = manifests
            .iter()
            .filter(|(_, (_, manifest))| manifest.package.is_some() && !manifest.bin.is_empty())
            .filter_map(|(folder, _)| workspaces[folder])
            .collect();
        let mut packages = Vec::new();
        let mut sources = Vec::new();
        for (folder, (document, manifest)) in &manifests {
            let Some(package) = &manifest.package else {
                continue;
            };
            let workspace = workspaces[folder];
            let application = !manifest.bin.is_empty();
            packages.push(Package {
                manifest: document.clone(),
                name: package.name.clone(),
                application,
                pinned: application
                    || workspace.is_some_and(|root| pinned_workspaces.contains(root)),
                edition: package
                    .edition
                    .get()
                    .ok()
                    .map(|edition| (*edition as u16).to_string()),
                rust_version: package
                    .rust_version
                    .as_ref()
                    .and_then(|version| version.get().ok().cloned()),
                dependencies: manifest.dependencies.keys().cloned().collect(),
                git_dependencies: manifest.git_dependencies(),
                lints: manifest.lint_settings(),
                toolchain: self.toolchain(&files, folder)?,
                clippy: self.clippy(&files, folder)?,
                member_of: workspace
                    .filter(|root| root != folder)
                    .map(Path::to_path_buf),
                tests: files
                    .iter()
                    .filter(|path| {
                        path.starts_with(folder.join("tests"))
                            && path.extension().is_some_and(|extension| extension == "rs")
                    })
                    .cloned()
                    .collect(),
            });
            sources.extend(self.sources(&files, folder, manifest, application)?);
        }
        Ok(Project::new(packages, sources))
    }

    /// The files Git tracks or would track, or every file outside Git, without build output.
    fn files(&self) -> Result<BTreeSet<PathBuf>, ReadError> {
        let mut files = BTreeSet::new();
        let walk = ignore::WalkBuilder::new(&self.root)
            .filter_entry(|entry| entry.file_name() != "target")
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
        Ok(files)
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

    fn manifest(&self, path: &Path) -> Result<Manifest, ReadError> {
        Manifest::from_path(self.root.join(path)).map_err(|source| ReadError::Manifest {
            path: path.to_path_buf(),
            source,
        })
    }

    fn settings<T: for<'de> Deserialize<'de>>(&self, path: &Path) -> Result<T, ReadError> {
        toml::from_str(&self.text(path)?).map_err(|source| ReadError::Settings {
            path: path.to_path_buf(),
            source,
        })
    }

    /// The first of `names` in `folder` or the nearest folder above it.
    fn nearest(files: &BTreeSet<PathBuf>, folder: &Path, names: &[&str]) -> Option<PathBuf> {
        folder.ancestors().find_map(|parent| {
            names
                .iter()
                .map(|name| parent.join(name))
                .find(|path| files.contains(path))
        })
    }

    fn toolchain(
        &self,
        files: &BTreeSet<PathBuf>,
        folder: &Path,
    ) -> Result<Option<Toolchain>, ReadError> {
        let Some(path) = Self::nearest(files, folder, &["rust-toolchain.toml"]) else {
            return Ok(None);
        };
        let settings: ToolchainFile = self.settings(&path)?;
        Ok(Some(Toolchain {
            file: self.document(&path)?,
            channel: settings.toolchain.channel,
            components: settings.toolchain.components,
            profile: settings.toolchain.profile,
        }))
    }

    fn clippy(
        &self,
        files: &BTreeSet<PathBuf>,
        folder: &Path,
    ) -> Result<Option<Clippy>, ReadError> {
        let Some(path) = Self::nearest(files, folder, &["clippy.toml", ".clippy.toml"]) else {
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
        files: &BTreeSet<PathBuf>,
        folder: &Path,
        manifest: &Manifest,
        application: bool,
    ) -> Result<Vec<Source>, ReadError> {
        let target = |path: &Option<String>| path.as_deref().map(|path| folder.join(path));
        let mut starts: Vec<(PathBuf, Crate)> = Vec::new();
        let library = manifest
            .lib
            .as_ref()
            .and_then(|product| target(&product.path))
            .or_else(|| Some(folder.join("src/lib.rs")));
        starts.extend(library.map(|path| (path, Crate::Library)));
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
        let crates = Crates {
            files,
            roots: starts.iter().map(|(path, _)| path.clone()).collect(),
        };

        let mut found = Vec::new();
        for (start, kind) in &starts {
            let mut pending = vec![(start.clone(), Vec::new(), *kind == Crate::Test)];
            let mut seen = BTreeSet::new();
            while let Some((path, module, test_only)) = pending.pop() {
                if !seen.insert(path.clone()) {
                    continue;
                }
                let text = self.text(&path)?;
                let syntax = syn::parse_file(&text).map_err(|source| ReadError::Rust {
                    path: path.clone(),
                    source,
                })?;
                let source =
                    Source::new(path.clone(), *kind, module, test_only, application, syntax);
                for declaration in source.declarations() {
                    if let Some(child) = crates.file_of(&path, &declaration) {
                        let mut module = source.module().to_vec();
                        module.extend(declaration.inline.iter().cloned());
                        module.push(declaration.name.clone());
                        pending.push((
                            child,
                            module,
                            source.is_test_only() || declaration.test_only,
                        ));
                    }
                }
                found.push(source);
            }
        }
        Ok(found)
    }
}

/// What a Cargo manifest says about the rules' subjects.
#[ext(ManifestExt)]
impl Manifest {
    /// Every dependency the manifest fetches from Git, in any table.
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
        tables
            .into_iter()
            .flatten()
            .filter_map(|(name, dependency)| match dependency {
                Dependency::Detailed(detail) => {
                    detail.git.as_ref().map(|repository| GitDependency {
                        name: name.clone(),
                        repository: repository.clone(),
                        rev: detail.rev.clone(),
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
