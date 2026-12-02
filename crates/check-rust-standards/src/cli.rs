use std::{
    error::Error,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

use clap::Parser;

use crate::checkout::{Checkout, OpenError, ReadError};

/// Check a Rust project against the Rust standards that need no judgment.
///
/// Prints one `path:line: RULE message` line per breach. Exits 1 when it finds any, and 2 when
/// it cannot read the project.
#[derive(Parser)]
#[command(name = "check-rust-standards", version)]
struct Arguments {
    /// The project's folder.
    #[arg(long)]
    root: PathBuf,
}

/// Why the check could not run.
#[derive(Debug, thiserror::Error)]
enum CheckError {
    #[error(transparent)]
    Open(#[from] OpenError),
    #[error(transparent)]
    Read(#[from] ReadError),
}

/// Run the command with the process's arguments.
pub fn run() -> ExitCode {
    let arguments = Arguments::parse();
    let checked = Checkout::open(&arguments.root)
        .map_err(CheckError::from)
        .and_then(|checkout| Ok(checkout.read()?));
    // A failed write is ignored: the exit status still reports the outcome.
    match checked {
        Ok(project) => {
            let diagnostics = project.diagnostics();
            let mut out = io::stdout().lock();
            for diagnostic in &diagnostics {
                let _ = writeln!(out, "{diagnostic}");
            }
            if diagnostics.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            let mut causes = vec![error.to_string()];
            let mut cause = error.source();
            while let Some(inner) = cause {
                causes.push(inner.to_string());
                cause = inner.source();
            }
            let _ = writeln!(io::stderr().lock(), "{}", causes.join(": "));
            ExitCode::from(2)
        }
    }
}
