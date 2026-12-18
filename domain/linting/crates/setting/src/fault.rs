use std::fmt;

use crate::Value;

/// What is wrong in a line of the spec, before the line is named.
#[derive(Debug)]
pub(crate) enum Fault {
    /// An argument that is no text, where texts are asked for: the first.
    NotText(Value),
    /// Not one argument, where one text is asked for.
    NotOneArgument,
    /// A property written, that is not of the kind asked for: its key, and what serde says of it.
    WrongKind { key: String, error: serde_json::Error },
    /// A property not written, that has to be: its key.
    MissingProperty(String),
    /// Arguments never asked for: the first.
    UnreadArgument(Value),
    /// A property never asked for: its key.
    UnreadProperty(String),
    /// A line inside, where the lines inside were never asked for: the name of the first.
    UnreadLine(String),
}

/// What is said of it after the line's name: `` takes one argument``.
impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotText(value) => write!(f, ": expected text, found {value}"),
            Self::NotOneArgument => write!(f, " takes one argument"),
            Self::WrongKind { key, error } => write!(f, ": `{key}` is something else: {error}"),
            Self::MissingProperty(key) => write!(f, " takes `{key}=`"),
            Self::UnreadArgument(value) => write!(f, " takes no argument: {value}"),
            Self::UnreadProperty(key) => write!(f, " has no property `{key}`"),
            Self::UnreadLine(inner) => write!(f, " has nothing inside it, not `{inner}`"),
        }
    }
}
