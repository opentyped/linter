use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer, ser::SerializeMap as _};

/// What is given of the code of something that is explored.
#[derive(Debug)]
pub enum Code {
    /// All of it, each line with its number.
    Whole(String),
    /// None: it is told by what in it was found, each with its own.
    Parts,
    /// None: there was no room left for it.
    NoRoom,
}

impl Serialize for Code {
    /// `code` with the text of what is whole, `cut` where there was no room, and nothing else.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Whole(text) => map.serialize_entry("code", text)?,
            Self::Parts => {}
            Self::NoRoom => map.serialize_entry("cut", &true)?,
        }
        map.end()
    }
}

impl Display for Code {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Whole(text) => f.write_str(text),
            Self::Parts => Ok(()),
            Self::NoRoom => writeln!(f, "there is no room for its code: `show` it"),
        }
    }
}
