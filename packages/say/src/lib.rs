//! What a program says in the terminal: the only place that prints.

use std::io::{Write as _, stderr, stdout};

/// Says `text` to who reads the answers, and ends the line. Whether somebody still reads them: one that went away
/// (`| head`) is no error.
pub fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}

/// Says what went wrong, beside the answers.
#[expect(clippy::let_underscore_must_use, reason = "who read it went away")]
pub fn error(text: &str) {
    let _ = writeln!(stderr(), "error: {text}");
}
