use std::{
    path::Path,
    sync::{Arc, Mutex, PoisonError, atomic::Ordering},
};

use anyhow::{Result, anyhow};
use rig_agent::{AgentBuilder, run::PromptError};
use rig_core::{DynModel, operation::Completion};
use source::{Cache, Folder};
use team::{Team, Toolbox};

use crate::{
    hands::Hands,
    watch::{Held, Told, Watch},
};

/// How much one piece of work may take.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// How many answers.
    pub turns: u32,
    /// How many tokens, those that are sent again with every answer included; any number when it is 0.
    pub tokens: u64,
}

/// What came of one piece of work.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Whose it was.
    pub architect: String,
    /// Which part of the code, when it was of one.
    pub part: Option<String>,
    /// What was said at the end.
    pub says: String,
    /// Why it was not brought to an end.
    pub trouble: Option<String>,
    /// How many answers it took.
    pub turns: u32,
    /// How many tokens.
    pub tokens: u64,
    /// What that cost in dollars, when the endpoint says so.
    pub cost: Option<f64>,
}

/// What work is done with.
#[derive(Clone)]
pub(crate) struct Desk {
    pub(crate) model: DynModel<Completion>,
    pub(crate) toolbox: Arc<Toolbox>,
    pub(crate) folder: Folder,
    pub(crate) cache: Cache,
    pub(crate) limits: Limits,
    pub(crate) told: Told,
}

/// What a piece of work is called: whose it is, and of which part.
fn title(architect: &str, part: Option<&str>) -> String {
    let part = part.and_then(|part| part.split('`').nth(1));
    part.map_or_else(|| architect.to_owned(), |part| format!("{architect} of {part}"))
}

impl Desk {
    /// Has the architect called `name` work on `part`, or on all.
    pub(crate) async fn work(&self, name: String, part: Option<String>) -> Outcome {
        let mut outcome = Outcome { architect: name, part, ..Outcome::default() };
        let done = self.done(&mut outcome).await;
        outcome.trouble = done.err().map(|error| format!("{error:#}"));
        outcome
    }

    async fn done(&self, outcome: &mut Outcome) -> Result<()> {
        let (root, cache) = (self.folder.root.clone(), self.cache.clone());
        let team = Team::of(&root, &cache)?;
        let architect = team.ready(&outcome.architect)?.clone();
        let (preamble, name) = (team.told(&architect), outcome.architect.clone());
        // It is read again each time: the spec may be another by now.
        let missing = move || missing(&root, &cache, &name).map_err(|error| format!("{error:#}"));
        let watch = Arc::new(Watch {
            title: outcome.title(),
            most: self.limits.tokens,
            told: Arc::clone(&self.told),
            missing: Arc::new(missing),
            turns: 0.into(),
            tokens: 0.into(),
            cost: Mutex::default(),
            unsaid: false.into(),
            reminded: 0.into(),
        });
        let hands = Hands::of(architect, Arc::clone(&self.toolbox), self.folder.clone())?;
        let agent = AgentBuilder::new(self.model.clone()).preamble(preamble);
        let agent = agent
            .dynamic_tools(hands.tools()?)
            .add_hook(Held(Arc::clone(&watch)))
            .record_to(Held(Arc::clone(&watch)))
            .build();
        let asked = outcome.part.as_ref().map_or_else(
            || "Begin.".to_owned(),
            |part| format!("Your part of the code is {part}. Others have the rest: look there only at what yours uses, or is used by. Begin."),
        );
        let answer = agent.prompt(asked).max_turns(self.limits.turns as usize).await;
        outcome.turns = watch.turns.load(Ordering::Relaxed);
        outcome.tokens = watch.tokens.load(Ordering::Relaxed);
        outcome.cost = *watch.cost.lock().unwrap_or_else(PoisonError::into_inner);
        let answer = answer.map_err(|error| match error {
            PromptError::Cancelled { reason, .. } => anyhow!(reason),
            other => other.into(),
        })?;
        outcome.says = answer.output();
        Ok(())
    }
}

/// What the linter says is missing for the work of the architect called `name` to be done.
fn missing(root: &Path, cache: &Cache, name: &str) -> Result<Vec<String>> {
    let team = Team::of(root, cache)?;
    Ok(team.missing(&team.find(name)?.definition.done))
}

impl Outcome {
    /// That the work of `architect` did not start, and why.
    pub(crate) fn failed(architect: &str, part: Option<String>, why: String) -> Self {
        Self { architect: architect.to_owned(), part, trouble: Some(why), ..Self::default() }
    }

    /// Whose it was, and of which part.
    #[must_use]
    pub fn title(&self) -> String {
        title(&self.architect, self.part.as_deref())
    }
}
