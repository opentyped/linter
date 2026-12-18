use std::fmt;

use strum::{Display, EnumString, VariantNames};

/// How general a layer is. What is more general knows nothing of what is less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Display, EnumString, VariantNames)]
#[strum(serialize_all = "lowercase")]
#[strum(parse_err_ty = UnknownLevel, parse_err_fn = UnknownLevel::new)]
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

/// A word written where a level goes, that names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownLevel(String);

impl UnknownLevel {
    fn new(word: &str) -> Self {
        Self(word.to_owned())
    }
}

impl fmt::Display for UnknownLevel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let all = Level::VARIANTS.join(", ");
        write!(f, "`{}` is no level: {all}, the most general first", self.0)
    }
}
