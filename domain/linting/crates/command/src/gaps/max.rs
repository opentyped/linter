use std::{
    fmt::{self, Display, Formatter},
    num::ParseIntError,
    str::FromStr,
};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many lines a section of the gaps shows at most, before it says how many more there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
// What an agent is told it takes is the number itself, and not a name for it.
#[schemars(inline)]
pub struct Max(pub usize);

/// As many as are read at a glance.
impl Default for Max {
    fn default() -> Self {
        Self(100)
    }
}

impl FromStr for Max {
    type Err = ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl Display for Max {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}
