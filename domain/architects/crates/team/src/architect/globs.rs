use std::fmt;

use crate::{
    Defect, Subject,
    architect::{Glob, Template},
};

/// Several patterns of paths, as an architect's file lists them.
#[derive(Clone, Debug)]
pub(crate) struct Globs(Vec<Glob>);

impl Globs {
    /// None.
    pub(crate) const NONE: Self = Self(Vec::new());

    /// Whether there are none.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Each for `subject`, in backticks, one after another.
    pub(crate) fn render(&self, subject: &Subject) -> String {
        let all: Vec<String> =
            self.0.iter().map(|it| format!("`{}`", it.render(subject))).collect();
        all.join(", ")
    }
}

/// The texts, when each is a pattern of paths.
impl TryFrom<Vec<Template>> for Globs {
    type Error = Defect;

    fn try_from(texts: Vec<Template>) -> Result<Self, Defect> {
        let all = texts.into_iter().map(Glob::try_from).collect::<Result<_, _>>();
        Ok(Self(all.map_err(Defect::BadGlob)?))
    }
}

/// As they are written, one after another.
impl fmt::Display for Globs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all: Vec<String> = self.0.iter().map(ToString::to_string).collect();
        f.write_str(&all.join(", "))
    }
}
