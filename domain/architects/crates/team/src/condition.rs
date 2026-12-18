use serde::{Deserialize, Deserializer};

use crate::{
    Lack, Subject,
    architect::Template,
    repository::{Path, Repository},
    spec::{Rule, Spec},
};

/// One thing an architect says of being done.
#[derive(Clone, Debug)]
pub(crate) enum Condition {
    /// A file is there.
    File(Template),
    /// The spec checks with a rule.
    Checked(Rule),
    /// `check` finds nothing.
    Clean,
}

impl Condition {
    /// Those its file says under `done`.
    pub(crate) fn read<'de, D: Deserializer<'de>>(done: D) -> Result<Vec<Self>, D::Error> {
        Ok(Conditions::deserialize(done)?.into())
    }

    /// What is missing for it to be so of `subject`, in `repository` and by `spec`; nothing when it is.
    pub(crate) fn lack(
        &self,
        subject: &Subject,
        repository: &Repository,
        spec: Option<&Spec>,
    ) -> Option<Lack> {
        match (self, spec) {
            (Self::File(template), _) => {
                let path = Path::from(&*template.render(subject));
                (!repository.has(&path)).then_some(Lack::NoFile(path))
            }
            (Self::Checked(_) | Self::Clean, None) => Some(Lack::NoSpec),
            (Self::Checked(rule), Some(spec)) => {
                (!spec.checks(rule)).then(|| Lack::Unchecked(rule.clone()))
            }
            (Self::Clean, Some(spec)) => match spec.problems() {
                Ok(0) => None,
                Ok(count) => Some(Lack::Found(count)),
                Err(why) => Some(Lack::Failed(why)),
            },
        }
    }
}

/// When an architect's work is done, as its file says: files that are there, rules the spec checks with, and
/// whether `check` finds nothing.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Conditions {
    #[serde(default)]
    files: Vec<Template>,
    #[serde(default)]
    rules: Vec<Rule>,
    #[serde(default)]
    clean: bool,
}

/// Each, in the order its file says them: the files, the rules, and last whether `check` finds nothing.
impl From<Conditions> for Vec<Condition> {
    fn from(Conditions { files, rules, clean }: Conditions) -> Self {
        let files = files.into_iter().map(Condition::File);
        let rules = rules.into_iter().map(Condition::Checked);
        files.chain(rules).chain(clean.then_some(Condition::Clean)).collect()
    }
}
