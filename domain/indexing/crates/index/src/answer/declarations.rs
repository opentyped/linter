use std::fmt::{self, Display, Formatter};

use super::Declaration;
use serde::{Serialize, Serializer, ser::SerializeStruct as _};

/// Declarations, each in one line; the first of more, where more were found than were asked for.
#[derive(Debug)]
pub struct Declarations {
    all: Vec<Declaration>,
    /// Whether it is cut at what was asked for: more were found.
    cut: bool,
}

impl Declarations {
    /// The first `max` of `found`, and whether there are more.
    #[must_use]
    pub(crate) fn first(found: &[store::Declaration], max: usize) -> Self {
        let all = found.iter().take(max).map(Declaration::from).collect();
        Self { all, cut: found.len() > max }
    }

    /// What says that there are more, where there are.
    fn more(&self) -> Option<String> {
        let first = self.all.len();
        self.cut.then(|| format!("these are the first {first}: there are more"))
    }
}

impl From<&[store::Declaration]> for Declarations {
    fn from(found: &[store::Declaration]) -> Self {
        Self { all: found.iter().map(Declaration::from).collect(), cut: false }
    }
}

impl From<Declaration> for Declarations {
    fn from(one: Declaration) -> Self {
        Self { all: vec![one], cut: false }
    }
}

impl Serialize for Declarations {
    /// A list, and where there are more, the list with what says so.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Some(more) = self.more() else { return self.all.serialize(serializer) };
        let mut cut = serializer.serialize_struct("Places", 2)?;
        cut.serialize_field("places", &self.all)?;
        cut.serialize_field("more", &more)?;
        cut.end()
    }
}

impl Display for Declarations {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.all.is_empty() {
            return writeln!(f, "nothing");
        }
        self.all.iter().try_for_each(|one| writeln!(f, "{one}"))?;
        self.more().map_or(Ok(()), |more| writeln!(f, "{more}"))
    }
}
