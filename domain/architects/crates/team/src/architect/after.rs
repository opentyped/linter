use std::fmt;

use itertools::Itertools as _;

use crate::architect::{Contradiction, Defect, Name};

/// What `after` says of one that comes after all the others.
const ALL: &str = "*";

/// Whom an architect comes after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum After {
    /// Those it names.
    Named(Vec<Name>),
    /// All the others, whose work it sums up: `*`.
    All,
}

impl After {
    /// What `after` of the architect `name` says: `*` alone is all the others.
    ///
    /// # Errors
    ///
    /// When `*` is among names.
    pub(crate) fn read(name: &Name, after: Vec<Name>) -> Result<Self, Defect> {
        match after.iter().position(|it| it.as_ref() == ALL) {
            None => Ok(Self::Named(after)),
            Some(_) if after.len() == 1 => Ok(Self::All),
            Some(_) => Err(Defect::Contradiction(name.clone(), Contradiction::AllAndNamed)),
        }
    }

    /// What the list of the team says of it: nothing, after nobody.
    pub(crate) fn phrase(&self) -> Option<String> {
        (*self != Self::Named(Vec::new())).then(|| format!("after {self}"))
    }

    /// Those it names: none, for all the others.
    pub(crate) fn names(&self) -> &[Name] {
        match self {
            Self::Named(names) => names,
            Self::All => &[],
        }
    }
}

/// As `after` says it.
impl fmt::Display for After {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(names) => f.write_str(&names.iter().join(", ")),
            Self::All => f.write_str(ALL),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::After;

    #[test]
    fn it_is_said_as_written() {
        let named = After::Named(vec!["a".to_owned().into(), "b".to_owned().into()]);
        assert_eq!(
            (named.to_string(), After::All.to_string()),
            ("a, b".to_owned(), "*".to_owned())
        );
    }
}
