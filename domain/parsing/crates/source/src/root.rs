//! The directory the paths of who asks are said from.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use error::Kind;
use position::Lines;

use crate::{Excerpt, Repository};

/// The directory the paths of who asks are said from, and where in it they are.
#[derive(Debug)]
pub struct Root {
    /// Where it is.
    pub directory: PathBuf,
    /// Where who asks is.
    pub here: PathBuf,
}

impl Root {
    /// The nearest directory above `here`, or that itself, that `is` one: in the same Git
    /// repository, as what is around one is another's.
    ///
    /// # Errors
    ///
    /// When there is no `here`.
    pub fn nearest(here: &Path, is: impl Fn(&Path) -> bool) -> Result<Option<Self>> {
        let here = here.canonicalize().map_err(|error| read_error(error, "."))?;
        // What is in no repository has no edge.
        let top = Repository::open(&here).ok().map(|repository| repository.top().to_owned());
        let mut inside = here
            .ancestors()
            .take_while(|above| top.as_ref().is_none_or(|top| above.starts_with(top)));
        let directory = inside.find(|above| is(above)).map(Path::to_owned);
        Ok(directory.map(|directory| Self { directory, here }))
    }

    /// The path from it of what is at `said`, as written where who asks is.
    ///
    /// # Errors
    ///
    /// When that is not in it.
    pub fn path(&self, said: &str) -> Result<String> {
        let mut full = PathBuf::new();
        for part in self.here.join(said).components() {
            match part {
                Component::ParentDir => drop(full.pop()),
                Component::CurDir => {}
                _ => full.push(part),
            }
        }
        let inside = full.strip_prefix(&self.directory);
        let inside = inside
            .context(Kind::InvalidArgument.message("provide a path within the repository"))?;
        Ok(inside
            .to_str()
            .context(Kind::InvalidArgument.message("repository path must be UTF-8"))?
            .to_owned())
    }

    /// The same, of something that is there.
    ///
    /// # Errors
    ///
    /// When it is not.
    pub fn existing(&self, said: &str) -> Result<String> {
        let inside = self.path(said)?;
        let exists =
            self.directory.join(&inside).try_exists().map_err(|e| read_error(e, &inside))?;
        ensure!(exists, Kind::NotFound.message(format!("there is no {inside}")));
        Ok(inside)
    }

    /// The bytes of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        fs::read(self.directory.join(path)).map_err(|e| read_error(e, path))
    }

    /// The text of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read, or is not UTF-8.
    pub fn text(&self, path: &str) -> Result<String> {
        String::from_utf8(self.read(path)?)
            .with_context(|| Kind::InvalidArgument.message(format!("{path} is not UTF-8")))
    }

    /// The `lines` of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn lines(&self, path: &str, lines: Lines) -> Result<Excerpt> {
        Ok(Excerpt::of(&String::from_utf8_lossy(&self.read(path)?), lines))
    }
}

/// Classify a read using only the repository-relative path in the public explanation.
#[must_use]
pub fn read_error(error: std::io::Error, path: &str) -> anyhow::Error {
    use std::io::ErrorKind;
    let kind = match error.kind() {
        ErrorKind::NotFound => Kind::NotFound,
        ErrorKind::PermissionDenied => Kind::PermissionDenied,
        ErrorKind::InvalidData
        | ErrorKind::InvalidInput
        | ErrorKind::IsADirectory
        | ErrorKind::NotADirectory => Kind::InvalidArgument,
        ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted => Kind::Unavailable,
        _ => return error.into(),
    };
    anyhow::Error::new(error).context(kind.message(format!("cannot read `{path}`")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use error::Error as Failure;
    use std::io::{Error, ErrorKind};

    #[test]
    fn expose_only_relative_paths() {
        let error = read_error(Error::new(ErrorKind::PermissionDenied, "private"), "src/lib.rs");
        assert!(error.is::<Error>());
        let public = Failure::from(error);
        assert_eq!(public.kind, Kind::PermissionDenied);
        assert_eq!(public.message, "cannot read `src/lib.rs`");
    }
}
