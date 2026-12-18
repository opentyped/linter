//! How to have the architects judge a repository: which agents to start, in which order, and with what.

use anyhow::{Context as _, Result};
use index::Index;

use crate::{
    Architect, Looks, Team,
    parts::{Part, parts},
};

impl Team {
    /// What an agent does to have them judge the repository: those that change something one after another,
    /// those that say what is wrong all at once, part by part, and who sums that up last.
    ///
    /// # Errors
    ///
    /// When the code or the spec does not read.
    pub fn plan(&self, index: &Index) -> Result<String> {
        let all = self.all().iter();
        let (changes, rest): (Vec<&Architect>, Vec<&Architect>) =
            all.partition(|one| !one.definition.writes.is_empty());
        let (sums, says): (Vec<&Architect>, Vec<&Architect>) =
            rest.into_iter().partition(|one| one.definition.looks == Looks::Notes);
        let parts = parts(self.arch(), index)?;
        let mut steps = Vec::new();
        for one in changes {
            let state =
                if self.missing(&one.definition.done).is_empty() { "holds" } else { "to do" };
            let name = &one.definition.name;
            steps.push(format!(
                "`{name}` ({state}): one agent, told by `architect` name=\"{name}\". It may change {}.",
                one.definition.writes.join(", ")
            ));
        }
        let mut at_once = Vec::new();
        for one in says {
            let name = &one.definition.name;
            let told = |part: &str| format!("`architect` name=\"{name}\" part=\"{part}\"");
            if one.definition.looks == Looks::Whole {
                at_once.push(format!("- `{name}`: `architect` name=\"{name}\""));
            } else {
                let each = parts.iter().map(|part| (&part.name, told(&part.name)));
                at_once.extend(each.map(|(part, told)| format!("- `{name}` of `{part}`: {told}")));
            }
        }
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
             is: it names the tools of this server that agent works with, and what it may change. What they \
             find they note here, by their names.\n\n{}",
            steps.collect::<Vec<_>>().join("\n")
        ))
    }

    /// The part of the code called `name`, in words.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub(crate) fn part(&self, index: &Index, name: &str) -> Result<Part> {
        let parts = parts(self.arch(), index)?;
        let found = parts.into_iter().find(|part: &Part| part.name == name);
        let found = found.map_or_else(|| Part::directory(index, name), |part| Ok(Some(part)))?;
        let none = || {
            format!(
                "there is no part `{name}`, nor code in a directory so called: {}",
                parts_named(self, index)
            )
        };
        found.with_context(none)
    }
}

/// The names of all parts, for who asked for another.
fn parts_named(team: &Team, index: &Index) -> String {
    let parts = parts(team.arch(), index).unwrap_or_default();
    parts.iter().map(|part| format!("`{}`", part.name)).collect::<Vec<_>>().join(", ")
}
