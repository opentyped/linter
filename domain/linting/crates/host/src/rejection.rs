use std::fmt::{self, Display, Formatter};

/// Why a module is not run.
#[derive(Debug)]
pub(crate) enum Rejection {
    /// It is not a rule: what it says of itself cannot be asked.
    NotARule,
    /// The module of the rule is no component.
    NotAComponent(String),
    /// The module of the rule was built for another version of the linter.
    OtherVersion(String),
}

impl Display for Rejection {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::NotARule => write!(f, "is not a rule"),
            Self::NotAComponent(rule) => write!(f, "loading rule `{rule}`"),
            Self::OtherVersion(rule) => write!(
                f,
                "rule `{rule}` was built for another version of the linter: `linter upgrade` \
                 takes this one's, and one of your own has to be built again"
            ),
        }
    }
}
