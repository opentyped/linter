use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::Piece;

/// What is explored of one file.
#[derive(Debug, Serialize)]
pub struct Excerpt {
    /// Its path.
    pub(crate) path: String,
    /// What in it, in its order.
    pub(crate) pieces: Vec<Piece>,
}

impl Display for Excerpt {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "## {}", self.path)?;
        self.pieces.iter().try_for_each(|piece| piece.fmt(f))
    }
}
