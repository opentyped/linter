use host::Finding;

/// A finding without its line: the same one after the code around it moved.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Problem {
    /// The rule that says so.
    pub(crate) rule: String,
    /// Where.
    pub(crate) path: String,
    /// What is wrong.
    pub(crate) message: String,
}

impl From<&Finding> for Problem {
    fn from(found: &Finding) -> Self {
        let Finding { rule, path, message, .. } = found.clone();
        Self { rule, path, message }
    }
}
