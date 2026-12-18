//! Names that stand for many: `./icons/*`.

/// A text where one `*` is any other: `icons/*.js`.
#[derive(Clone, Debug)]
pub(crate) struct Wildcard {
    /// What is before the `*`, or all of it.
    before: String,
    after: Option<String>,
}

/// How a text is as a wildcard says.
pub(crate) struct Match<'a> {
    /// How much of the text the wildcard fixes before its `*`: one without a `*` fixes it all.
    pub(crate) fixed: usize,
    /// What the `*` is.
    pub(crate) capture: &'a str,
}

impl Wildcard {
    /// Whether `text` is as this says, and how.
    pub(crate) fn fit<'a>(&self, text: &'a str) -> Option<Match<'a>> {
        let Some(after) = &self.after else {
            return (self.before == text).then_some(Match { fixed: usize::MAX, capture: "" });
        };
        let capture = text.strip_prefix(&*self.before)?.strip_suffix(&**after)?;
        Some(Match { fixed: self.before.len(), capture })
    }
}

impl From<&str> for Wildcard {
    fn from(text: &str) -> Self {
        match text.split_once('*') {
            Some((before, after)) => Self { before: before.into(), after: Some(after.into()) },
            None => Self { before: text.into(), after: None },
        }
    }
}
