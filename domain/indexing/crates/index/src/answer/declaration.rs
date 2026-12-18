use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// Something declared, in one line: where it is, and its header. `bank.py:12  pub function save(amount)`
#[derive(Clone, Debug, Serialize)]
pub struct Declaration {
    /// Its path and first line: `bank.py:12`.
    pub(crate) at: String,
    /// What it takes and gives: `pub function save(amount)`.
    #[serde(rename = "is")]
    pub(crate) header: String,
}

impl From<&store::Declaration> for Declaration {
    fn from(one: &store::Declaration) -> Self {
        Self { at: one.place(), header: one.signature.clone() }
    }
}

impl Display for Declaration {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.header)
    }
}
