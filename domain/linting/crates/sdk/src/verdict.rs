use crate::{Finding, Refusal};

/// What a rule answers for one line of the spec on one place: what it found, or why it cannot be checked.
pub type Verdict = Result<Vec<Finding>, Refusal>;
