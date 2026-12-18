use crate::architect::Lack;

/// Whether an architect's work holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// All it says of being done is so.
    Holds,
    /// What is missing, in the order of what it says of being done.
    ToDo(Vec<Lack>),
}

impl Status {
    /// What is missing: nothing, when it holds.
    pub(crate) fn lacks(&self) -> &[Lack] {
        match self {
            Self::Holds => &[],
            Self::ToDo(lacks) => lacks,
        }
    }
}

/// Of what is missing: the spec is said once, where it first is.
impl FromIterator<Lack> for Status {
    fn from_iter<T: IntoIterator<Item = Lack>>(iter: T) -> Self {
        let mut all: Vec<Lack> = Vec::new();
        for lack in iter {
            if lack != Lack::NoSpec || !all.contains(&Lack::NoSpec) {
                all.push(lack);
            }
        }
        if all.is_empty() { Self::Holds } else { Self::ToDo(all) }
    }
}
