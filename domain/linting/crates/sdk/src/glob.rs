//! What a spec makes of a glob of paths: the sentence it refuses one with, and the same glob in every directory.

use path::Glob;

/// The glob `text` writes, or that it is no path, and why: one sentence of the spec.
pub(crate) fn read(text: &str) -> Result<Glob, String> {
    text.parse().map_err(|why| format!("`{text}` is no path: {why}"))
}

/// `glob` in every directory, `**/` before it, when it is one in no directory of its own.
pub(crate) fn anywhere(glob: &Glob) -> Option<Glob> {
    let text = glob.as_str();
    if text.contains('/') {
        return None;
    }
    format!("**/{text}").parse().ok()
}
