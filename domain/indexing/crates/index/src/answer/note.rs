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

    /// It, as it is shown with what it is on: `ada on save: rounds down`, or `ada: …` on a file.
    pub(crate) fn line(&self) -> String {
        let store::Note { qualified, author, text, .. } = &self.note;
        match qualified.as_str() {
            "" => format!("{author}: {text}"),
            _ => format!("{author} on {qualified}: {text}"),
        }
    }

    /// Each of `notes` as its line, as they are given with what they are on.
    pub(crate) fn lines<S: Serializer>(notes: &[Self], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(notes.iter().map(Self::line))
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
