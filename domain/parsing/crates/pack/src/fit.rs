/// Whether a version is one that a range asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// It is one.
    Yes,
    /// It is not.
    No,
    /// The pack cannot tell: its manager's versions are not compared, or one of the two is not
    /// what it can read.
    Unknown,
}

impl From<bool> for Fit {
    fn from(fits: bool) -> Self {
        if fits { Self::Yes } else { Self::No }
    }
}
