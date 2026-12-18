use std::fmt::{self, Display, Formatter};

/// What a file's name ends in, from its last dot: `.ts`; its whole name when it has none: `Makefile`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Extension<'a>(&'a str);

impl<'a> From<&'a str> for Extension<'a> {
    /// That of the file at `path`.
    fn from(path: &'a str) -> Self {
        let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
        Self(name.rfind('.').map_or(name, |at| &name[at..]))
    }
}

impl Display for Extension<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}
