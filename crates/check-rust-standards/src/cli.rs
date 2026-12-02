use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

use anyhow::Result;
use clap::Parser;

use crate::{checkout::Checkout, domain::diagnostic::Diagnostic};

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

impl Arguments {
    fn check(&self) -> Result<Vec<Diagnostic>> {
        Ok(Checkout::open(&self.root)?.read()?.diagnostics())
    }
}

/// Run the command with the process's arguments.
pub fn run() -> ExitCode {
    // A failed write is ignored: the exit status still reports the outcome.
    match Arguments::parse().check() {
        Ok(diagnostics) => {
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
            let _ = writeln!(io::stderr().lock(), "{error:#}");
            ExitCode::from(2)
        }
    }
}
