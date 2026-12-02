//! Check a Rust project against the Rust standards that need no judgment.
use std::process::ExitCode;

use check_rust_standards::cli;

fn main() -> ExitCode {
    cli::run()
}
