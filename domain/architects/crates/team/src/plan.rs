//! How to have the architects judge a repository: which agents to start, in which order, and with what.

use std::fmt;

use crate::{
    Architect, Subject, Team,
    architect::{Globs, Phase, Status},
    repository::Repository,
    spec::Spec,
};

/// The steps in which one's own agents do the team's work, each done before the next begins.
pub(crate) struct Plan<'a>(Vec<Step<'a>>);

/// One step of a plan.
pub(crate) enum Step<'a> {
    /// One that changes files, alone, whether its work holds, and the files it may change.
    Alone(&'a Architect, Status, &'a Globs),
    /// Those that note what is wrong, all at once.
    Together(Vec<&'a Architect>),
    /// One that sums up, when all before are done.
    Last(&'a Architect),
}

impl<'a> Plan<'a> {
    /// That of `team`, in `repository` and by `spec`: those that change files one after another, those that note
    /// all at once, and each that sums up last. A step with nobody in it is left out.
    pub(crate) fn of(team: &'a Team, repository: &Repository, spec: Option<&Spec>) -> Self {
        let alone = |one: &'a Architect| {
            let writes = one.role.writes()?;
            Some(Step::Alone(one, one.role.status(&Subject::Whole, repository, spec), writes))
        };
        let mut steps: Vec<Step<'a>> = team.into_iter().filter_map(alone).collect();
        let together: Vec<&Architect> = team.find_by_phase(Phase::Reviewing).collect();
        if !together.is_empty() {
            steps.push(Step::Together(together));
        }
        steps.extend(team.find_by_phase(Phase::Summing).map(Step::Last));
        Self(steps)
    }
}

/// What an agent is told to do with them, the steps numbered.
impl fmt::Display for Plan<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let steps: Vec<String> =
            self.0.iter().enumerate().map(|(at, step)| format!("{}. {step}", at + 1)).collect();
        write!(
            f,
            "Have the architects judge this repository with agents of your own, in these steps: each that is \
             started in one is done before the next step begins. Give each agent what `architect` says, as it \
             is: it says what that agent may change. Each has all the tools of this server. To have one judge \
             only a directory, give it as `subject`. What they find they note here, by their names.\n\n{}",
            steps.join("\n")
        )
    }
}

/// Who is started in it, and how.
impl fmt::Display for Step<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Alone(one, status, writes) => {
                let (name, state) = (&one.name, one.role.state(status));
                write!(
                    f,
                    "`{name}` ({state}): one agent, told by `architect` name=\"{name}\". It may change {writes}."
                )
            }
            Self::Together(all) => {
                let all: Vec<String> = all
                    .iter()
                    .map(|one| format!("- `{0}`: `architect` name=\"{0}\"", one.name))
                    .collect();
                write!(f, "All at once, one agent each:\n{}", all.join("\n"))
            }
            Self::Last(one) => write!(
                f,
                "When all of those are done: one agent, told by `architect` name=\"{}\". Its answer is the \
                 report: give it to the person as it is.",
                one.name
            ),
        }
    }
}
