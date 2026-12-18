use std::fmt;

use anyhow::Result;
use arch::Accepted;
use spec::Stored as _;

use crate::{
    Architect, Subject, Team,
    architect::Status,
    repository::Repository,
    spec::{Rule, Spec},
};

/// The team listed in its order, each with whether its work holds; then the rules of the spec it does not ask
/// about, and how many problems are accepted.
pub(crate) struct Roster<'a> {
    /// Each, with whether its work holds of all of the code.
    rows: Vec<(&'a Architect, Status)>,
    /// The rules of the spec that run programs.
    running: &'a [Rule],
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
        let (running, accepted) = match spec {
            Some(spec) => (spec.running(), spec.accepted()?),
            None => (&[][..], 0),
        };
        Ok(Self { rows, running, accepted })
    }
}

/// One line each, and one more for each thing it lacks.
impl fmt::Display for Roster<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = Vec::new();
        for (one, status) in &self.rows {
            let after = one.after.phrase().map(|after| format!(", {after}")).unwrap_or_default();
            let state = one.role.state(status);
            lines.push(format!("{} ({state}{after}): {}", one.name, one.about));
            lines.extend(status.lacks().iter().map(|lack| format!("  {lack}")));
        }
        if !self.running.is_empty() {
            let running: Vec<String> = self.running.iter().map(ToString::to_string).collect();
            let running = running.join(", ");
            lines.push(format!("not asked, as they run programs: {running}; `linter check` does"));
        }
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
