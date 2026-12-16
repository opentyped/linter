//! Names that stand for many: `./icons/*`.

/// A text where one `*` is any other: `icons/*.js`.
#[derive(Clone, Debug)]
pub(crate) struct Pattern {
    /// What is before the `*`, or all of it.
    before: String,
    after: Option<String>,
}

/// How a text is as a pattern says.
pub(crate) struct Fit<'a> {
    /// How much of its start the pattern says: one without a `*` says the most.
    pub(crate) length: usize,
    /// What the `*` is.
    pub(crate) rest: &'a str,
}

impl Pattern {
    pub(crate) fn new(text: &str) -> Self {
        match text.split_once('*') {
            Some((before, after)) => Self { before: before.into(), after: Some(after.into()) },
            None => Self { before: text.into(), after: None },
        }
    }

    /// Whether `text` is as this says, and how.
    pub(crate) fn fits<'a>(&self, text: &'a str) -> Option<Fit<'a>> {
        let Some(after) = &self.after else {
            return (self.before == text).then_some(Fit { length: usize::MAX, rest: "" });
        };
        let rest = text.strip_prefix(&*self.before)?.strip_suffix(&**after)?;
        Some(Fit { length: self.before.len(), rest })
    }
}

/// Whether `text` is `name`, or something in it.
pub(crate) fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}
