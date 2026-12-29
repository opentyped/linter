use std::io::{ErrorKind, Result, Write};

/// Writes `text` to `out` as one line, without the blanks it ends in, and whether it is still read: a reader that
/// went away (`| head`) is no error, any other failure (a full disk) is.
///
/// # Errors
///
/// When `out` fails to take it for any other reason than that its reader is gone.
pub fn line(out: &mut impl Write, text: &str) -> Result<bool> {
    written(writeln!(out, "{}", text.trim_end()))
}

/// Returns false when the reader closed a result stream early.
/// Prompts that require delivery must propagate the original write error.
///
/// # Errors
///
/// Returns every write failure except a broken pipe.
pub fn written(result: Result<()>) -> Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(false),
        Err(error) => Err(error),
    }
}

/// Escape control characters for terminal display while preserving newlines and tabs.
#[must_use]
pub fn terminal_text(input: &str) -> String {
    let mut text = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_control() && !matches!(ch, '\n' | '\t') {
            text.extend(ch.escape_default());
        } else {
            text.push(ch);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use std::io::{Error, ErrorKind, Result, Write};

    use super::line;

    /// A writer that fails, each time, as `kind` says.
    struct Failing(ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> Result<usize> {
            Err(Error::from(self.0))
        }

        fn flush(&mut self) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_is_written_without_its_end() {
        let mut out = Vec::new();
        assert!(line(&mut out, "a b \n").is_ok_and(|read| read));
        assert_eq!(out, b"a b\n");
    }

    #[test]
    fn a_reader_gone_is_no_error() {
        assert!(line(&mut Failing(ErrorKind::BrokenPipe), "a").is_ok_and(|read| !read));
    }

    #[test]
    fn a_full_disk_is_an_error() {
        let failed =
            line(&mut Failing(ErrorKind::StorageFull), "a").err().map(|error| error.kind());
        assert_eq!(failed, Some(ErrorKind::StorageFull));
    }
}
