use std::fmt;

use crate::{Architect, architect::Globs, work::Status};

/// One step of a plan: one of the phases of the team's work.
pub(crate) enum Step<'a> {
    /// One that changes files, alone, whether its work holds, and the files it may change.
    Writing(&'a Architect, Status, &'a Globs),
    /// Those that note what is wrong, all at once.
    Reviewing(Vec<&'a Architect>),
    /// One that sums up, when all before are done.
    Summing(&'a Architect),
}

/// Who is started in it, and how.
impl fmt::Display for Step<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Writing(one, status, writes) => {
                let (name, role) = (&one.name, one.role.phrase(status));
                write!(
                    f,
                    "`{name}` ({role}): one agent, told by `architect` name=\"{name}\". It may change {writes}."
                )
            }
            Self::Reviewing(all) => {
                let all: Vec<String> = all
                    .iter()
                    .map(|one| format!("- `{0}`: `architect` name=\"{0}\"", one.name))
                    .collect();
                write!(f, "All at once, one agent each:\n{}", all.join("\n"))
            }
            Self::Summing(one) => write!(
                f,
                "When all of those are done: one agent, told by `architect` name=\"{}\". Its answer is the \
                 report: give it to the person as it is.",
                one.name
            ),
        }
    }
}
