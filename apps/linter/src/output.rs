//! The only place that prints. A reader that went away (`| head`) is no error.

use std::io::{Write as _, stderr, stdout};

pub(crate) fn line(text: &str) {
    let _ = writeln!(stdout(), "{text}");
}

pub(crate) fn error(text: &str) {
    let _ = writeln!(stderr(), "error: {text}");
}
