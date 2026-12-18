use std::fmt;

use crate::fault::Fault;

/// What the person who wrote the spec is told of one line of it: the line's name, and what is wrong.
#[derive(Debug)]
pub struct Refusal {
    name: String,
    fault: Fault,
}

impl Refusal {
    /// That `fault` is in the line called `name`.
    pub(crate) fn new(name: &str, fault: Fault) -> Self {
        Self { name: name.to_owned(), fault }
    }
}

/// One sentence, which the spec puts after the number of the line.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = &self.name;
        match &self.fault {
            Fault::NotText(value) => write!(f, "`{name}`: expected text, found {value}"),
            Fault::NotOne => write!(f, "`{name}` takes one name"),
            Fault::WrongKind { key, error } => {
                write!(f, "`{name}`: `{key}` is something else: {error}")
            }
            Fault::MissingProperty(key) => write!(f, "`{name}` takes `{key}=`"),
            Fault::UnreadArgument(value) => write!(f, "`{name}` takes no argument: {value}"),
            Fault::UnreadProperty(key) => write!(f, "`{name}` has no property `{key}`"),
            Fault::UnreadInside(inner) => {
                write!(f, "`{name}` has nothing inside it, not `{inner}`")
            }
        }
    }
}
