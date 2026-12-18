use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::User;

/// What uses something: what is certain, and apart from it what may, by a name alone.
#[derive(Debug, Serialize)]
pub struct Users<T: User> {
    #[serde(rename = "sure")]
    certain: Vec<T>,
    #[serde(skip_serializing_if = "hides::<T>")]
    maybe: Vec<T>,
}

impl<T: User> Users<T> {
    /// `certain`, and of `maybe` what is not among it.
    #[must_use]
    pub(crate) fn new(certain: Vec<T>, mut maybe: Vec<T>) -> Self {
        maybe.retain(|one| !certain.contains(one));
        Self { certain, maybe }
    }

    /// What is certain.
    #[must_use]
    pub(crate) fn certain(&self) -> &[T] {
        &self.certain
    }

    /// What may be, by a name alone.
    #[must_use]
    pub(crate) fn maybe(&self) -> &[T] {
        &self.maybe
    }

    /// What may be, by a name alone, and no more.
    #[must_use]
    pub(crate) fn into_maybe(self) -> Vec<T> {
        self.maybe
    }
}

/// Whether JSON leaves out `maybe`.
fn hides<T: User>(maybe: &[T]) -> bool {
    T::HIDES_NO_MAYBE && maybe.is_empty()
}

impl<T: User> Display for Users<T> {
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
