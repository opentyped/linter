//! How far a change of something goes: what depends on it, and by how many uses.

use std::fmt::{self, Display, Formatter};

use super::{Caller, Consumer as _, Declaration};
use serde::Serialize;

/// How far a change of something goes.
#[derive(Debug, Serialize)]
pub struct Impact {
    /// What is known to use it, however far, the nearest first.
    #[serde(rename = "sure")]
    pub(super) dependents: Vec<Dependent>,
    /// What may use it, by its name alone: what those go to is for who looks at them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) maybe: Vec<Caller>,
}

impl Display for Impact {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { dependents, maybe } = self;
        // How much it is, before all of it.
        let far: Vec<String> = dependents
            .chunk_by(|one, next| one.depth == next.depth)
            .map(|same| format!("{} at step {}", same.len(), same[0].depth))
            .collect();
        if far.is_empty() {
            writeln!(f, "nothing is known to use it")?;
        } else {
            writeln!(f, "a change goes to {}: {}", dependents.len(), far.join(", "))?;
        }
        dependents.iter().try_for_each(|dependent| writeln!(f, "{dependent}"))?;
        if !maybe.is_empty() {
            writeln!(f, "{}", Caller::MAYBE)?;
        }
        maybe.iter().try_for_each(|one| writeln!(f, "{one}"))
    }
}

/// Something a change goes to, as it depends on what changes, and by how many uses.
#[derive(Debug, Serialize)]
pub(super) struct Dependent {
    /// By how many uses, the fewest.
    pub(super) depth: u32,
    /// What.
    #[serde(flatten)]
    pub(super) declaration: Declaration,
}

impl From<&store::dependents::Dependent> for Dependent {
    fn from(dependent: &store::dependents::Dependent) -> Self {
        Self { depth: dependent.depth, declaration: Declaration::from(&dependent.declaration) }
    }
}

impl Display for Dependent {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.depth, self.declaration)
    }
}
