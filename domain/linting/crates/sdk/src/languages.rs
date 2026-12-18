use crate::{
    Kinds, Place, Refusal,
    bindings::opentyped::linter::code::{self, Kind},
};

/// The languages the project is in, as the kinds of declaration they have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Languages {
    kinds: Vec<Kind>,
}

impl Languages {
    /// Those of the project, as the linter tells them.
    pub(crate) fn told() -> Self {
        Self { kinds: Kind::ALL.iter().copied().filter(|kind| code::is_spoken(*kind)).collect() }
    }

    /// Whether one of them has `kind` at all.
    #[must_use]
    pub fn has(&self, kind: Kind) -> bool {
        self.kinds.contains(&kind)
    }

    /// Nothing, when a language has each of `kinds`, or `place` has no code: what is asked of a kind no
    /// language has would be true whatever is written.
    ///
    /// # Errors
    ///
    /// With the first that none has.
    pub fn admit(&self, kinds: &Kinds, place: &Place) -> Result<(), Refusal> {
        let lacked =
            kinds.into_iter().find(|kind| !self.has(**kind)).filter(|_| !place.code.is_empty());
        lacked.map_or(Ok(()), |kind| Err(format!("no language here has a `{kind}`").into()))
    }
}
