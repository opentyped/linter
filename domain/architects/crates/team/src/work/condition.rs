use crate::{
    Subject, Template,
    repository::{Path, Repository},
    spec::{Rule, Spec},
    work::Lack,
};

/// One thing an architect says of being done.
#[derive(Clone, Debug)]
pub(crate) enum Condition {
    /// Something is at a path: a file or a directory.
    Path(Template),
    /// The spec checks with a rule.
    Checked(Rule),
    /// `check` finds nothing.
    Clean,
}

impl Condition {
    /// What is missing for it to be so of `subject`, in `repository` and by `spec`; nothing when it is.
    pub(crate) fn lack(
        &self,
        subject: &Subject,
        repository: &Repository,
        spec: Option<&Spec>,
    ) -> Option<Lack> {
        match (self, spec) {
            (Self::Path(template), _) => {
                let path = Path::from(&*template.render(subject));
                (!repository.has(&path)).then_some(Lack::NoPath(path))
            }
            (Self::Checked(_) | Self::Clean, None) => Some(Lack::NoSpec),
            (Self::Checked(rule), Some(spec)) => {
                (!spec.checks(rule)).then(|| Lack::Unchecked(rule.clone()))
            }
            (Self::Clean, Some(spec)) => match spec.problems() {
                Ok(0) => None,
                Ok(count) => Some(Lack::Problems(count)),
                Err(why) => Some(Lack::Error(why)),
            },
        }
    }
}
