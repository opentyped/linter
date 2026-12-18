use crate::module::bindings::opentyped::packages::{
    aliases::Aliasing,
    manifests::{Manifest, Workspace},
};

/// What a pack that does not say `fits` says.
#[must_use]
pub const fn unknown(_: Option<&str>, _: &str) -> Option<bool> {
    None
}

/// What a pack that reads no manifest says.
///
/// # Errors
///
/// Always.
pub const fn unread(_: &str, _: &[String]) -> Result<Manifest, &'static str> {
    Err("there is no manifest to read")
}

/// What a pack that does not say `gather` says.
///
/// # Errors
///
/// Always.
pub const fn nothing(_: &str) -> Result<Workspace, &'static str> {
    Err("this manager has no such file")
}

/// What a pack that does not say `aliases` says.
///
/// # Errors
///
/// Always.
pub const fn none(_: &str, _: &str) -> Result<Aliasing, &'static str> {
    Err("nothing here has such names")
}

/// `text` without the mark some editors start a file with: it is no part of what is said, and
/// would put every line in the wrong place.
#[must_use]
pub fn unmarked(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}
