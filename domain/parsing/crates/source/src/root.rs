//! The directory the paths of who asks are said from.

mod excerpt;

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use lang::Lines;

pub use self::excerpt::Excerpt;
use crate::Repository;

/// The directory the paths of who asks are said from, and where in it they are.
#[derive(Clone, Debug)]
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
        let here = here.canonicalize().with_context(|| here.display().to_string())?;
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
        let inside =
            inside.with_context(|| format!("{said} is not in {}", self.directory.display()))?;
        Ok(inside.to_str().with_context(|| format!("{said} is not UTF-8"))?.to_owned())
    }

    /// The same, of something that is there.
    ///
    /// # Errors
    ///
    /// When it is not.
    pub fn existing(&self, said: &str) -> Result<String> {
        let inside = self.path(said)?;
        ensure!(self.directory.join(&inside).exists(), "there is no {said}");
        Ok(inside)
    }

    /// The bytes of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        fs::read(self.directory.join(path)).with_context(|| path.to_owned())
    }

    /// The text of the file at `path`, from it.
    ///
    /// # Errors
    ///
    /// When that cannot be read, or is not UTF-8.
    pub fn text(&self, path: &str) -> Result<String> {
        String::from_utf8(self.read(path)?).with_context(|| path.to_owned())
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
