use std::fmt::{self, Display, Formatter};

/// How large some files are: how many, and their lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Size {
    /// How many files.
    files: usize,
    /// How many lines, of the files a language reads: of others none are known.
    lines: usize,
}

impl Size {
    /// The same, with one file more, of `lines`.
    pub(super) const fn add(&mut self, lines: usize) {
        self.files += 1;
        self.lines += lines;
    }
}

/// `3 files, 7 lines`, and only `3 files` where no line is known.
impl Display for Size {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{} files", self.files)?;
        if self.lines > 0 {
            write!(f, ", {} lines", self.lines)?;
        }
        Ok(())
    }
}
