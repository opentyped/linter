use std::fmt;

use anyhow::Result;
use arch::Accepted;
use source::Repository;
use spec::Stored as _;

use crate::{Architect, Subject, Team, spec::Spec, work::Status};

/// The team listed in its order, each with whether its work holds; then what the spec leaves to `linter check`,
/// and how many problems are accepted.
pub(crate) struct Roster<'a> {
    /// Each, with whether its work holds of all of the code.
    rows: Vec<(&'a Architect, Status)>,
    /// The spec they are judged by.
    spec: Option<&'a Spec>,
    /// How many problems are accepted.
    accepted: usize,
}

impl<'a> Roster<'a> {
    /// That of `team`, in `repository` and by `spec`.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub(crate) fn of(
        team: &'a Team,
        repository: &Repository,
        spec: Option<&'a Spec>,
    ) -> Result<Self> {
        let status = |one: &'a Architect| (one, one.role.status(&Subject::Whole, repository, spec));
        let rows = team.into_iter().map(status).collect();
        let accepted = spec.map(Spec::accepted).transpose()?.unwrap_or_default();
        Ok(Self { rows, spec, accepted })
    }
}

/// One line each, and one more for each thing it lacks.
impl fmt::Display for Roster<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = Vec::new();
        for (one, status) in &self.rows {
            let after =
                one.predecessors.phrase().map(|after| format!(", {after}")).unwrap_or_default();
            let role = one.role.phrase(status);
            lines.push(format!("{} ({role}{after}): {}", one.name, one.about));
            lines.extend(status.lacks().iter().map(|lack| format!("  {lack}")));
        }
        lines.extend(self.spec.map(ToString::to_string).filter(|left| !left.is_empty()));
        // It holds because somebody said that it may: who reads this is to know.
        if self.accepted > 0 {
            let accepted = self.accepted;
            lines.push(format!(
                "{accepted} problems are accepted in {}, and still there",
                Accepted::FILE
            ));
        }
        f.write_str(&lines.join("\n"))
    }
}
