//! What was found, to be read.

use std::fmt::{self, Display, Formatter};

use crate::found::{
    Around, Excerpt, Explored, Found, Noted, Piece, Place, Reached, Shown, Status, Tests, Use,
};

/// Each of `all`, on a line of its own.
fn lines(f: &mut Formatter, all: impl IntoIterator<Item = impl Display>) -> fmt::Result {
    all.into_iter().try_for_each(|one| writeln!(f, "{one}"))
}

impl Display for Found {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Places(all) if all.is_empty() => writeln!(f, "nothing"),
            Self::Places(all) => lines(f, all),
            Self::Shown(one) => one.fmt(f),
            Self::Explored(explored) => explored.fmt(f),
            Self::Around(around) if around.sure.is_empty() && around.maybe.is_empty() => {
                writeln!(f, "nothing")
            }
            Self::Around(around) => around.fmt(f),
            Self::Reached(reached) => reached.fmt(f),
            Self::Tests(tests) => tests.fmt(f),
            Self::Files(all) => lines(f, all),
            Self::Most { places, more } => {
                lines(f, places)?;
                writeln!(f, "{more}")
            }
            Self::Notes(all) if all.is_empty() => writeln!(f, "nothing"),
            Self::Notes(all) => lines(f, all),
            Self::Noted { noted } => writeln!(f, "noted on {noted}"),
            Self::Status(status) => status.fmt(f),
        }
    }
}

impl Display for Place {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.is)
    }
}

impl Display for Noted {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { of, author, text, gone } = self;
        let gone = if *gone { " (it is there no more)" } else { "" };
        write!(f, "{of}{gone}\n  {author}: {text}")
    }
}

impl Display for Use {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}  {}", self.at, self.what)
    }
}

impl Display for Around {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        lines(f, &self.sure)?;
        if self.maybe.is_empty() {
            return Ok(());
        }
        writeln!(f, "maybe, by the name alone:")?;
        lines(f, &self.maybe)
    }
}

impl Display for Reached {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { sure, maybe } = self;
        // How much it is, before all of it.
        let far: Vec<String> = sure
            .chunk_by(|one, next| one.depth == next.depth)
            .map(|same| format!("{} at step {}", same.len(), same[0].depth))
            .collect();
        if !far.is_empty() {
            writeln!(f, "a change goes to {}: {}", sure.len(), far.join(", "))?;
        }
        sure.iter().try_for_each(|step| writeln!(f, "{}  {}", step.depth, step.place))?;
        if sure.is_empty() {
            writeln!(f, "nothing is known to use it")?;
        }
        if !maybe.is_empty() {
            writeln!(f, "maybe, by the name alone:")?;
        }
        lines(f, maybe)
    }
}

impl Display for Shown {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.place)?;
        self.notes.iter().try_for_each(|note| writeln!(f, "note: {note}"))?;
        // What it is comes first: what is around it may be more than there is room for.
        f.write_str(&self.code)?;
        let Around { sure, maybe } = &self.used_by;
        for (what, all) in [("used by", sure), ("maybe used by", maybe), ("uses", &self.uses)] {
            if !all.is_empty() {
                writeln!(f, "{what}:")?;
                all.iter().try_for_each(|one| writeln!(f, "  {one}"))?;
            }
        }
        Ok(())
    }
}

impl Display for Explored {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        lines(f, &self.files)?;
        if !self.links.is_empty() {
            writeln!(f, "## how it hangs together")?;
        }
        lines(f, &self.links)
    }
}

impl Display for Excerpt {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "## {}", self.path)?;
        self.pieces.iter().try_for_each(|piece| piece.fmt(f))
    }
}

impl Display for Piece {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { place, users, maybe, .. } = self;
        let maybe = if *maybe > 0 { format!(", maybe {maybe} more") } else { String::new() };
        writeln!(f, "{place}  (used in {users} places{maybe})")?;
        self.notes.iter().try_for_each(|note| writeln!(f, "note: {note}"))?;
        if self.cut {
            writeln!(f, "there is no room for its code: `show` it")?;
        }
        self.code.as_ref().map_or(Ok(()), |code| f.write_str(code))
    }
}

impl Display for Tests {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.sure.is_empty() && self.maybe.is_empty() {
            return writeln!(f, "no test that is known");
        }
        lines(f, &self.sure)?;
        if !self.maybe.is_empty() {
            writeln!(f, "maybe, by the name of what they call alone:")?;
        }
        lines(f, &self.maybe)
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let Self { root, files, tests, languages, declared, meaning } = self;
        writeln!(f, "{root}: {files} files, {tests} of them tests, {declared} things declared")?;
        languages.iter().try_for_each(|(language, count)| writeln!(f, "  {count} {language}"))?;
        let how = if *meaning { "words and meaning" } else { "words alone: `init` gets the model" };
        writeln!(f, "searched by {how}")
    }
}
