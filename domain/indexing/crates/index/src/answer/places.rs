use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer, ser::SerializeStruct as _};
use store::Declaration;

use super::Place;

/// Declarations, each in one line; the first of more, where more were found than were asked for.
#[derive(Debug)]
pub struct Places {
    all: Vec<Place>,
    /// Whether it is cut at what was asked for: more were found.
    cut: bool,
}

impl Places {
    /// The first `max` of `found`, and whether there are more.
    #[must_use]
    pub(crate) fn first(found: &[Declaration], max: usize) -> Self {
        let all = found.iter().take(max).map(Place::from).collect();
        Self { all, cut: found.len() > max }
    }

    /// What says that there are more, where there are.
    fn more(&self) -> Option<String> {
        let first = self.all.len();
        self.cut.then(|| format!("these are the first {first}: there are more"))
    }
}

impl From<&[Declaration]> for Places {
    fn from(found: &[Declaration]) -> Self {
        Self { all: found.iter().map(Place::from).collect(), cut: false }
    }
}

impl From<Place> for Places {
    fn from(one: Place) -> Self {
        Self { all: vec![one], cut: false }
    }
}

impl Serialize for Places {
    /// A list, and where there are more, the list with what says so.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Some(more) = self.more() else { return self.all.serialize(serializer) };
        let mut cut = serializer.serialize_struct("Places", 2)?;
        cut.serialize_field("places", &self.all)?;
        cut.serialize_field("more", &more)?;
        cut.end()
    }
}

impl Display for Places {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.all.is_empty() {
            return writeln!(f, "nothing");
        }
        self.all.iter().try_for_each(|one| writeln!(f, "{one}"))?;
        self.more().map_or(Ok(()), |more| writeln!(f, "{more}"))
    }
}
