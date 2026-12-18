use std::fmt;

use crate::contract::opentyped::linter::files::Level;

/// As the spec writes it: `domain`.
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Std => "std",
            Self::External => "external",
            Self::Domain => "domain",
            Self::Entrypoint => "entrypoint",
        })
    }
}
