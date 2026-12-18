use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::Dependent;

use super::Place;

/// Something a change goes to, and by how many uses.
#[derive(Debug, Serialize)]
pub struct Step {
    /// By how many uses, the fewest.
    pub(crate) depth: u32,
    /// What.
    #[serde(flatten)]
    pub(crate) place: Place,
}

impl From<&Dependent> for Step {
    fn from(dependent: &Dependent) -> Self {
        Self { depth: dependent.depth, place: Place::from(&dependent.declaration) }
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.depth, self.place)
    }
}
