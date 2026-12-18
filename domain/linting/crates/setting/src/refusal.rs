mod fault;

use std::fmt;

pub(crate) use fault::Fault;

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

/// One sentence, which the spec puts after the number of the line: `` `returns` takes one argument``.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "`{}`{}", self.name, self.fault)
    }
}
