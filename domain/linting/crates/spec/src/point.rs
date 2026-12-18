use std::fmt::{self, Display, Formatter};

/// One point of what the spec's own words mean.
#[derive(Clone, Debug)]
pub(crate) struct Point(String);

impl Point {
    /// Whether it speaks of `word`: it has it in backticks, alone or as it starts a line, as `` `except "<path>"` ``.
    pub(crate) fn speaks_of(&self, word: &str) -> bool {
        [format!("`{word}`"), format!("`{word} ")].iter().any(|it| self.0.contains(it))
    }
}

impl From<String> for Point {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
