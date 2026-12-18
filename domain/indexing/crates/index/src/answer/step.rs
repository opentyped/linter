use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::Place;

/// Something a change goes to, and by how many uses.
#[derive(Debug, Serialize)]
pub struct Step {
    /// By how many uses, the fewest.
    pub depth: u32,
    /// What.
    #[serde(flatten)]
    pub place: Place,
}

impl Display for Step {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.depth, self.place)
    }
}
