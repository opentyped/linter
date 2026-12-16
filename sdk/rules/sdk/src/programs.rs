//! The programs a spec lets a rule run.

use crate::bindings::opentyped::linter::process::{self, Output};

/// Runs `program` in `directory`, a path from the root, when the spec lets this rule. One
/// with a `/` is a file of the repository, in `directory` or the nearest one above it.
///
/// # Errors
///
/// When it does not, or the program does not start.
pub fn run(program: &str, args: &[&str], directory: &str) -> Result<Output, String> {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    process::run(program, &args, directory)
}

/// `path`, as a program run in `directory` printed it, from the repository's root.
#[must_use]
pub fn from_root(directory: &str, path: &str) -> String {
    if !path.starts_with('/') && !directory.is_empty() {
        return format!("{directory}/{path}");
    }
    let inside = path.strip_prefix(&process::root()).and_then(|path| path.strip_prefix('/'));
    inside.unwrap_or(path).to_owned()
}
