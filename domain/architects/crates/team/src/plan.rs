//! How to have the architects judge a repository: which agents to start, in which order, and with what.

mod step;

use std::fmt;

use itertools::Itertools as _;

pub(crate) use step::Step;

use crate::{Architect, Subject, Team, architect::Phase, repository::Repository, spec::Spec};

/// The steps in which one's own agents do the team's work, each done before the next begins.
pub(crate) struct Plan<'a>(Vec<Step<'a>>);

impl<'a> Plan<'a> {
    /// That of `team`, in `repository` and by `spec`: those that change files one after another, those that note
    /// all at once, and each that sums up last. A step with nobody in it is left out.
    pub(crate) fn of(team: &'a Team, repository: &Repository, spec: Option<&Spec>) -> Self {
        let writing = |one: &'a Architect| {
            let writes = one.role.writes()?;
            Some(Step::Writing(one, one.role.status(&Subject::Whole, repository, spec), writes))
        };
        let mut steps: Vec<Step<'a>> = team.into_iter().filter_map(writing).collect();
        let reviewers: Vec<&Architect> = team.find_by_phase(Phase::Reviewing).collect();
        if !reviewers.is_empty() {
            steps.push(Step::Reviewing(reviewers));
        }
        steps.extend(team.find_by_phase(Phase::Summing).map(Step::Summing));
        Self(steps)
    }
}

/// What an agent is told to do with them, the steps numbered.
impl fmt::Display for Plan<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut steps = self.0.iter().enumerate().map(|(at, step)| format!("{}. {step}", at + 1));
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
