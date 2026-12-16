//! The only place that prints. A reader that went away (`| head`) is no error.

use std::io::{Write as _, stderr, stdout};

/// Whether somebody still reads it.
pub(crate) fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}

#[expect(clippy::let_underscore_must_use, reason = "who read it went away")]
pub(crate) fn error(text: &str) {
    let _ = writeln!(stderr(), "{text}");
}
