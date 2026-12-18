//! How far a change of something goes, step by step.

use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::reach::Dependent;

use super::{Caller, Declaration, User as _};

/// How far a change of something goes.
#[derive(Debug, Serialize)]
pub struct Impact {
    /// What is known to use it, however far, the nearest first.
    #[serde(rename = "sure")]
    pub(crate) steps: Vec<Step>,
    /// What may use it, by its name alone: what those go to is for who looks at them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) maybe: Vec<Caller>,
}

impl Display for Impact {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { steps, maybe } = self;
        // How much it is, before all of it.
        let far: Vec<String> = steps
            .chunk_by(|one, next| one.depth == next.depth)
            .map(|same| format!("{} at step {}", same.len(), same[0].depth))
            .collect();
        if far.is_empty() {
            writeln!(f, "nothing is known to use it")?;
        } else {
            writeln!(f, "a change goes to {}: {}", steps.len(), far.join(", "))?;
        }
        steps.iter().try_for_each(|step| writeln!(f, "{step}"))?;
        if !maybe.is_empty() {
            writeln!(f, "{}", Caller::MAYBE)?;
        }
        maybe.iter().try_for_each(|one| writeln!(f, "{one}"))
    }
}

/// Something a change goes to, and by how many uses.
#[derive(Debug, Serialize)]
pub struct Step {
    /// By how many uses, the fewest.
    pub(crate) depth: u32,
    /// What.
    #[serde(flatten)]
    pub(crate) declaration: Declaration,
}

impl From<&Dependent> for Step {
    fn from(dependent: &Dependent) -> Self {
        Self { depth: dependent.depth, declaration: Declaration::from(&dependent.declaration) }
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.depth, self.declaration)
    }
}
