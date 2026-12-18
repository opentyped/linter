use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::Declaration;

/// Something declared, in one line: where it is, and its header. `bank.py:12  pub function save(amount)`
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    /// Its path and first line: `bank.py:12`.
    pub(crate) at: String,
    /// What it takes and gives: `pub function save(amount)`.
    #[serde(rename = "is")]
    pub(crate) header: String,
}

impl From<&Declaration> for Place {
    fn from(one: &Declaration) -> Self {
        Self { at: one.place(), header: one.signature.clone() }
    }
}

impl Display for Place {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.header)
    }
}
