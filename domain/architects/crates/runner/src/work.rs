use std::{path::Path, time::Duration};

use anyhow::{Result, ensure};
use chat::{Answer, Call, Endpoint};
use serde_json::{Value, json};
use source::{Cache, Folder};
use team::Team;
use tool::Toolbox;

use crate::hands::Hands;

/// How often who says that it is done, and is not, is told so.
const REMINDED: u32 = 3;

/// How much one piece of work may take.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// How many answers.
    pub turns: u32,
    /// How many tokens, those that are sent again with every answer included.
    pub tokens: u64,
}

/// What came of one piece of work.
#[derive(Debug)]
pub struct Outcome {
    /// Whose it was.
    pub architect: String,
    /// Which part of the code, when it was of one.
    pub part: Option<String>,
    /// What was said at the end.
    pub says: String,
    /// What the linter says is missing.
    pub missing: Vec<String>,
    /// Why it was not brought to an end.
    pub trouble: Option<String>,
    /// How many answers it took.
    pub turns: u32,
    /// How many tokens.
    pub tokens: u64,
}

/// What one piece of work is done with.
#[derive(Clone, Copy)]
pub(crate) struct Desk<'a> {
    pub(crate) endpoint: &'a Endpoint,
    pub(crate) toolbox: &'a Toolbox,
    pub(crate) folder: &'a Folder,
    pub(crate) cache: &'a Cache,
    pub(crate) limits: Limits,
    /// Who is told what is going on.
    pub(crate) told: &'a (dyn Fn(&str) + Sync),
}

impl Desk<'_> {
    /// Has the architect called `name` work on `part`, or on all.
    pub(crate) fn work(self, name: &str, part: Option<String>) -> Outcome {
        let mut outcome = Outcome {
            architect: name.to_owned(),
            part,
            says: String::new(),
            missing: Vec::new(),
            trouble: None,
            turns: 0,
            tokens: 0,
        };
        outcome.trouble = self.talk(&mut outcome).err().map(|error| format!("{error:#}"));
        outcome
    }

    /// The conversation, until it is done: what came of it so far is in `outcome`.
    fn talk(self, outcome: &mut Outcome) -> Result<()> {
        let team = self.team()?;
        let architect = team.ready(&outcome.architect)?;
        let hands = Hands::of(architect, self.toolbox, self.folder)?;
        let tools = hands.tools();
        let part = outcome.part.as_ref().map_or_else(
            || "Begin.".to_owned(),
            |part| format!("Your part of the code is {part}. Others have the rest: look there only at what yours uses, or is used by. Begin."),
        );
        let mut said = vec![
            json!({ "role": "system", "content": team.told(architect) }),
            json!({ "role": "user", "content": part }),
        ];
        let mut reminded = 0;
        loop {
            let Limits { turns, tokens } = self.limits;
            ensure!(outcome.turns < turns, "it was not done in {turns} answers");
            ensure!(outcome.tokens < tokens, "it was not done with {tokens} tokens");
            let Answer { message, text, calls, tokens } =
                self.endpoint.answer(&said, &tools, &wait)?;
            outcome.turns += 1;
            outcome.tokens += tokens;
            said.push(message);
            if !calls.is_empty() {
                let names: Vec<&str> = calls.iter().map(|call| call.name.as_str()).collect();
                (self.told)(&format!("{}: {}", outcome.title(), names.join(", ")));
                said.extend(calls.into_iter().map(|call| answered(&hands, call)));
                continue;
            }
            outcome.says = text;
            // It is read again: the spec may be another by now.
            outcome.missing = self.team()?.missing(&architect.definition.done);
            if outcome.missing.is_empty() {
                return Ok(());
            }
            ensure!(reminded < REMINDED, "it says that it is done, and is not");
            reminded += 1;
            said.push(reminder(&outcome.missing));
        }
    }

    fn team(self) -> Result<Team> {
        Team::of(Path::new(&self.folder.root), self.cache)
    }
}

/// What comes of `call`, as the endpoint is told it.
fn answered(hands: &Hands, call: Call) -> Value {
    let Call { id, name, arguments } = call;
    let answer = match arguments {
        Ok(arguments) => hands.call(&name, arguments),
        Err(error) => error,
    };
    json!({ "role": "tool", "tool_call_id": id, "content": answer })
}

fn reminder(missing: &[String]) -> Value {
    let missing = missing.join("\n- ");
    json!({ "role": "user", "content": format!("It is not done. The linter says:\n\n- {missing}") })
}

/// An endpoint that has no time is asked again later.
fn wait(time: Duration) {
    // linter:allow deny -- nothing is done at once here: it waits
    std::thread::sleep(time);
}

impl Outcome {
    /// Whose it was, and of which part.
    #[must_use]
    pub fn title(&self) -> String {
        let part = self.part.as_ref().and_then(|part| part.split('`').nth(1));
        part.map_or_else(|| self.architect.clone(), |part| format!("{} of {part}", self.architect))
    }
}
