use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::{Excerpt, Link};

/// What a question is about, with its code, by file, and how that hangs together.
#[derive(Debug, Serialize)]
pub struct Exploration {
    /// By file, the most first.
    pub(crate) files: Vec<Excerpt>,
    /// Which of what is shown uses which: `pay uses save at bank.py:8`.
    pub(crate) links: Vec<Link>,
}

impl Display for Exploration {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.files.iter().try_for_each(|file| writeln!(f, "{file}"))?;
        if !self.links.is_empty() {
            writeln!(f, "## how it hangs together")?;
        }
        self.links.iter().try_for_each(|link| writeln!(f, "{link}"))
    }
}
