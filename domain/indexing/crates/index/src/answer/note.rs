use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer, ser::SerializeStruct as _};

/// A note on a file or on what is in it, and whether that is there no more by the name it was noted on.
#[derive(Debug)]
pub struct Note {
    /// What was said, by whom, and of what.
    note: store::Note,
    /// Whether what it is of is there no more, by that name.
    gone: bool,
}

impl Note {
    /// `note`, where `declared` is all that is declared in its file now.
    pub(crate) fn new(note: store::Note, declared: &[store::Declaration]) -> Self {
        let gone = !declared.iter().any(|one| one.qualified == note.qualified);
        Self { note, gone }
    }
}

impl Serialize for Note {
    /// What it is of, who said it, what, and whether that is there no more.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut note = serializer.serialize_struct("Note", 4)?;
        note.serialize_field("of", &self.note.anchor())?;
        note.serialize_field("author", &self.note.author)?;
        note.serialize_field("text", &self.note.text)?;
        note.serialize_field("gone", &self.gone)?;
        note.end()
    }
}

impl Display for Note {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let store::Note { author, text, .. } = &self.note;
        let gone = if self.gone { " (it is there no more)" } else { "" };
        write!(f, "{}{gone}\n  {author}: {text}", self.note.anchor())
    }
}

/// Shows each of `lines`, what was noted on something, under it: `note: ada on save: rounds down`.
pub(super) fn show(f: &mut Formatter, lines: &[String]) -> fmt::Result {
    lines.iter().try_for_each(|line| writeln!(f, "note: {line}"))
}
