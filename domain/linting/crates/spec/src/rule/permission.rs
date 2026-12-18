use std::fmt::{self, Display, Formatter};

/// What a rule may run: a program, and the words its arguments start with, apart by spaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission(String);

impl Permission {
    /// `text` as a permission; none when it is blank.
    #[must_use]
    pub(crate) fn read(text: &str) -> Option<Self> {
        (!text.trim().is_empty()).then(|| Self(text.to_owned()))
    }

    /// Whether it lets `program` run with `arguments`: they start with its words.
    #[must_use]
    pub fn lets(&self, program: &str, arguments: &[String]) -> bool {
        let mut given = std::iter::once(program).chain(arguments.iter().map(String::as_str));
        self.0.split_whitespace().all(|word| given.next() == Some(word))
    }
}

/// As the spec writes it.
impl Display for Permission {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
