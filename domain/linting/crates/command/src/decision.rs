use std::fmt::{self, Display, Formatter};

/// What is for the person to decide, and for no agent: what is wrong may stay, and what the spec names may be
/// another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// That all that is wrong now stays.
    Accept,
    /// That what was accepted and is gone is forgotten.
    Forget,
    /// That the spec names what this release has.
    Upgrade,
    /// That every module the spec names is taken as it is now.
    Update,
}

/// As the person asks for it: `lock --update`.
impl Display for Decision {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Accept => "accept",
            Self::Forget => "forget",
            Self::Upgrade => "upgrade",
            Self::Update => "lock --update",
        })
    }
}
