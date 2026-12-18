use std::fmt::{self, Display, Formatter};

/// One `run "…"` of a rule in arch.spec: a program, and the words its arguments start with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Permission(String);

impl Permission {
    /// Whether it lets `program` run with `args`: they start with its words.
    pub(crate) fn lets(&self, program: &str, args: &[String]) -> bool {
        let mut given = std::iter::once(program).chain(args.iter().map(String::as_str));
        self.0.split_whitespace().all(|word| given.next() == Some(word))
    }
}

/// As arch.spec writes it.
impl From<&str> for Permission {
    fn from(words: &str) -> Self {
        Self(words.to_owned())
    }
}

/// As arch.spec writes it.
impl Display for Permission {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
