use std::{fmt, str::FromStr};

/// How general a layer is. What is more general knows nothing of what is less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// It would mean the same in any other project: next to a standard library.
    Std,
    /// Another project of a like domain could use it as it is.
    External,
    /// What this project is about.
    Domain,
    /// Where it is started, and all is put together.
    Entrypoint,
}

impl Level {
    /// Every one, the most general first.
    pub const ALL: [Self; 4] = [Self::Std, Self::External, Self::Domain, Self::Entrypoint];

    /// What a spec calls it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Std => "std",
            Self::External => "domain-external",
            Self::Domain => "domain",
            Self::Entrypoint => "entrypoint",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl FromStr for Level {
    type Err = String;

    fn from_str(word: &str) -> Result<Self, String> {
        Self::ALL.into_iter().find(|level| level.word() == word).ok_or_else(|| {
            let all = Self::ALL.map(Self::word).join(", ");
            format!("`{word}` is no level: {all}, the most general first")
        })
    }
}
