//! The team that comes with the program: the files of its architects, and their skills, are written in it.

use anyhow::{Context as _, Result};
use include_dir::{Dir, File, include_dir};

use crate::{Architect, Refusal, architect::Defect, repository::Path};

/// The files of its architects.
static ARCHITECTS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../team");

/// Their skills, each `<name>.md`.
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../skills");

/// Its architects, read as those of a spec are, in the order of their files.
///
/// # Errors
///
/// Never, when the program is as it was tested.
pub(crate) fn architects() -> Result<Vec<Architect>, Refusal> {
    let text = |file: &File| file.contents_utf8().map(str::to_owned).context("it is no text");
    let skill =
        |name: &str| text(SKILLS.get_file(format!("{name}.md")).context("it is not there")?);
    let read = |file: &File| {
        let invalid =
            |defect| Refusal::Invalid(Path::from(&*file.path().display().to_string()), defect);
        let text = text(file).map_err(|error| invalid(Defect::Unreadable(error)))?;
        Architect::read(&text, skill).map_err(invalid)
    };
    ARCHITECTS.files().map(read).collect()
}

#[cfg(test)]
mod tests {
    use crate::Refusal;

    /// None of them is ever refused.
    #[test]
    fn each_reads() -> Result<(), Refusal> {
        assert!(!super::architects()?.is_empty());
        Ok(())
    }
}
