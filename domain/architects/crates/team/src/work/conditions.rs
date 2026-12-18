use serde::Deserialize;
use source::Repository;
use spec::Name;

use crate::{
    Subject, Template,
    spec::Spec,
    work::{Condition, Status},
};

/// All an architect says of being done, in the order its file says them: the files, the rules, and last whether
/// `check` finds nothing.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(from = "Section")]
pub(crate) struct Conditions(Vec<Condition>);

impl Conditions {
    /// Whether it says nothing.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether they hold of `subject`, in `repository` and by `spec`.
    pub(crate) fn status(
        &self,
        subject: &Subject,
        repository: &Repository,
        spec: Option<&Spec>,
    ) -> Status {
        self.0.iter().filter_map(|it| it.lack(subject, repository, spec)).collect()
    }
}

/// The `done` section of an architect's file, as it is written: files that are there, rules the spec checks with,
/// and whether `check` finds nothing.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    #[serde(default)]
    files: Vec<Template>,
    #[serde(default)]
    rules: Vec<String>,
    #[serde(default)]
    clean: bool,
}

impl From<Section> for Conditions {
    fn from(Section { files, rules, clean }: Section) -> Self {
        let files = files.into_iter().map(Condition::Path);
        let rules = rules.iter().map(|rule| Condition::Checked(Name::from(rule.as_str())));
        Self(files.chain(rules).chain(clean.then_some(Condition::Clean)).collect())
    }
}
