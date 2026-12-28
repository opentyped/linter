//! The code of a repository, read: what each file says by itself, and what its manifests say
//! together.

mod file;
mod installation;
mod selection;
mod suite;

use std::{cell::RefCell, sync::Arc};

use anyhow::Result;
use lang::{Language, Parser};
use packaging::{Listing, Project};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use thread_local::ThreadLocal;
use wasm::runtime::Engine;

pub use self::{file::File, installation::Installation, selection::Selection, suite::Suite};
use crate::{Entry, Languages, Root};

/// The code of a repository, read: what each file says by itself, and what the manifests say
/// together.
pub struct Code {
    /// Each file read, in the order given.
    pub files: Vec<File>,
    /// What its manifests, workspace files and alias files say.
    pub project: Project,
    /// What it was read in.
    pub languages: Vec<Arc<Language>>,
    /// What was left out of it.
    pub left_out: Vec<Entry>,
}

impl Code {
    /// What `selection` reads of the files under `root`, in `languages` as they were loaded in
    /// `runtime`, on every core: those `tests` holds are test code, beside what the languages know
    /// as that.
    ///
    /// # Errors
    ///
    /// When a file cannot be read, or a manifest is none.
    pub fn read(
        root: &Root,
        languages: &Languages,
        selection: Selection,
        tests: &(dyn Fn(&str) -> bool + Sync),
        runtime: &Engine,
    ) -> Result<Self> {
        let Selection { read, left_out } = selection;
        let listing = Listing { root: &root.directory, paths: &read };
        let project =
            Project::read(listing, &languages.packs).map_err(crate::root::package_error)?;
        let suite = Suite::of(tests, languages, &read)?;
        // A grammar takes longer to load than most files to read: each thread loads it once.
        let parsers = ThreadLocal::new();
        let file = |path: String| {
            let parser = parsers.get_or_try(|| Parser::new(runtime).map(RefCell::new))?;
            let test = suite.contains(&path);
            match languages.reading(&path) {
                Some(language) => File::read(path, test, language, root, &mut parser.borrow_mut()),
                None => Ok(File::unread(path, test, &project.packages)),
            }
        };
        let files: Vec<Result<File>> = read.into_par_iter().map(file).collect();
        // The first that fails is told of, and not whichever was read first.
        let files = files.into_iter().collect::<Result<_>>()?;
        let languages = languages.into_iter().cloned().collect();
        Ok(Self { files, project, languages, left_out })
    }
}
