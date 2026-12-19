use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use globset::{Error, GlobBuilder, GlobMatcher};

/// A pattern of paths, as a shell takes them: `*` is any text within one name and never crosses `/`, `**` any
/// number of names: `packages/*`, `src/**/*.ts`.
#[derive(Clone, Debug)]
pub struct Glob(GlobMatcher);

impl Glob {
    /// Whether it matches all of `path`.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.0.is_match(path)
    }

    /// It as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.glob().glob()
    }
}

/// The glob `text` writes, or why it is none: `[` opens a class it never closes.
impl FromStr for Glob {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        Ok(Self(GlobBuilder::new(text).literal_separator(true).build()?.compile_matcher()))
    }
}

impl Display for Glob {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::Glob;

    #[test]
    fn a_star_stays_in_one_name() {
        let glob: Glob = "src/*.rs".parse().unwrap();
        assert!(glob.matches("src/lib.rs"));
        assert!(!glob.matches("src/glob/mod.rs"));
        let deep: Glob = "src/**/*.rs".parse().unwrap();
        assert!(deep.matches("src/lib.rs") && deep.matches("src/glob/mod.rs"));
        assert_eq!((deep.as_str(), deep.to_string().as_str()), ("src/**/*.rs", "src/**/*.rs"));
        let refused = "src/[".parse::<Glob>().unwrap_err().to_string();
        assert_eq!(refused, "error parsing glob 'src/[': unclosed character class; missing ']'");
    }
}
