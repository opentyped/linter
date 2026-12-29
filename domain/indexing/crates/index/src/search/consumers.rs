use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// Formatting policy for callers and affected tests.
pub trait Consumer: Display + Serialize + PartialEq {
    /// What is said when there is none, certain or not.
    const NONE: &str;
    /// What is said before those that may be.
    const MAYBE: &str;
    /// Whether JSON leaves out that none may be.
    const HIDES_NO_MAYBE: bool;
}

/// Resolved consumers and unconfirmed name matches, without duplicates across groups.
#[derive(Debug, Serialize)]
pub struct Consumers<T: Consumer> {
    #[serde(rename = "sure")]
    certain: Vec<T>,
    #[serde(skip_serializing_if = "hides::<T>")]
    maybe: Vec<T>,
}

impl<T: Consumer> Consumers<T> {
    /// `certain`, and of `maybe` what is not among it.
    #[must_use]
    pub(super) fn new(certain: Vec<T>, mut maybe: Vec<T>) -> Self {
        maybe.retain(|one| !certain.contains(one));
        Self { certain, maybe }
    }

    /// What is certain.
    #[must_use]
    pub(super) fn certain(&self) -> &[T] {
        &self.certain
    }

    /// What may be, by a name alone.
    #[must_use]
    pub(super) fn maybe(&self) -> &[T] {
        &self.maybe
    }

    /// What may be, by a name alone, and no more.
    #[must_use]
    pub(super) fn into_maybe(self) -> Vec<T> {
        self.maybe
    }
}

/// Whether JSON leaves out `maybe`.
fn hides<T: Consumer>(maybe: &[T]) -> bool {
    T::HIDES_NO_MAYBE && maybe.is_empty()
}

impl<T: Consumer> Display for Consumers<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { certain, maybe } = self;
        if certain.is_empty() && maybe.is_empty() {
            return writeln!(f, "{}", T::NONE);
        }
        certain.iter().try_for_each(|one| writeln!(f, "{one}"))?;
        if !maybe.is_empty() {
            writeln!(f, "{}", T::MAYBE)?;
        }
        maybe.iter().try_for_each(|one| writeln!(f, "{one}"))
    }
}
