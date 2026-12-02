//! Check a Rust project against the Rust standards that need no judgment.

/// A project's folder on disk, read into the domain's model.
pub mod checkout;
/// The command line.
pub mod cli;
/// The project model and the rules it is checked against.
pub mod domain;
