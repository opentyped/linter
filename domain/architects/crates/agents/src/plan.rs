//! How to have the architects judge a repository: which agents to start, in which order, and with what.

use anyhow::Result;

use crate::{Architect, Status, Subject, Team};

impl Team {
    /// What an agent does to have them judge the repository: those that change something one after another,
    /// those that say what is wrong all at once, and who sums that up last.
    ///
    /// # Errors
    ///
    /// When the code or the spec does not read.
    pub(crate) fn plan(&self) -> Result<String> {
        let all = self.all().iter();
        let (changes, rest): (Vec<&Architect>, Vec<&Architect>) =
            all.partition(|one| !one.definition.writes.is_empty());
        let (sums, says): (Vec<&Architect>, Vec<&Architect>) =
            rest.into_iter().partition(|one| one.definition.is_last());
        let mut steps = Vec::new();
        for one in changes {
            let state = if self.status(&one.definition.done, &Subject::Whole) == Status::Holds {
                "holds"
            } else {
                "to do"
            };
            let name = &one.definition.name;
            steps.push(format!(
                "`{name}` ({state}): one agent, told by `architect` name=\"{name}\". It may change {}.",
                one.definition.writes.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
            ));
        }
        let at_once = says.iter().map(|one| {
            let name = &one.definition.name;
            format!("- `{name}`: `architect` name=\"{name}\"")
        });
        let at_once: Vec<String> = at_once.collect();
        if !at_once.is_empty() {
            steps.push(format!("All at once, one agent each:\n{}", at_once.join("\n")));
        }
        for one in sums {
            let name = &one.definition.name;
            steps.push(format!(
                "When all of those are done: one agent, told by `architect` name=\"{name}\". Its answer is the \
                 report: give it to the person as it is."
            ));
        }
        let steps = steps.iter().enumerate().map(|(at, step)| format!("{}. {step}", at + 1));
        Ok(format!(
            "Have the architects judge this repository with agents of your own, in these steps: each that is \
             started in one is done before the next step begins. Give each agent what `architect` says, as it \
             is: it says what that agent may change. Each has all the tools of this server. To have one judge \
             only a directory, give it as `subject`. What they find they note here, by their names.\n\n{}",
            steps.collect::<Vec<_>>().join("\n")
        ))
    }
}
