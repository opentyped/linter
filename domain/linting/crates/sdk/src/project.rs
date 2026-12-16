use std::{cell::RefCell, collections::HashMap};

use crate::{
    bindings::{
        Request,
        opentyped::linter::{
            code::{self, Kind},
            files::{self, Place},
        },
    },
    packages::Packages,
};

/// What a rule applies to, and what it may ask.
#[derive(Debug)]
pub struct Project {
    /// The layers around the check, outermost first; none at the top of the spec.
    pub layers: Vec<String>,
    /// The layers beside the innermost one, itself among them, and those inside each:
    /// `runtime`, `runtime/host`.
    pub beside: Vec<String>,
    /// The layers inside it, or all of them, in the same way.
    pub within: Vec<String>,
    /// Every instance of the innermost layer: directories or files.
    pub instances: Vec<String>,
    /// Every file in it. They can be read: the repository is at `/`.
    pub files: Vec<String>,
    /// The ones in a known language, tests left out.
    pub sources: Vec<String>,
    /// The ones Git does not track yet.
    pub untracked: Vec<String>,
    /// What their manifests say.
    pub packages: Packages,
    /// What was asked of files already: it is asked of few, and often.
    known: RefCell<HashMap<String, Vec<Place>>>,
}

impl From<Request> for Project {
    fn from(request: Request) -> Self {
        let Request { layers, beside, within, instances, files, sources, untracked, .. } = request;
        Self {
            layers,
            beside,
            within,
            instances,
            files,
            sources,
            untracked,
            packages: Packages::default(),
            known: RefCell::default(),
        }
    }
}

impl Project {
    /// What the file at `path` says, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(&self, path: &str) -> Result<Option<String>, String> {
        match std::fs::read_to_string(std::path::Path::new("/").join(path)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{path}: {error}")),
        }
    }

    /// Whether a language of the spec has `path`: there is nothing to ask of another but its
    /// text.
    #[must_use]
    pub fn is_known(&self, path: &str) -> bool {
        files::is_known(path)
    }

    /// Whether the repository has a file at `path`: one that the spec ignores too.
    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        files::exists(path)
    }

    /// `words`, kinds joined by `|`, when each is one that a language here has.
    ///
    /// # Errors
    ///
    /// With the first that is not: what asks for it is true of whatever is written.
    pub fn kinds(&self, words: String) -> Result<String, String> {
        for word in words.split('|') {
            let kind = Kind::ALL.iter().find(|kind| kind.word() == word);
            let kind =
                kind.ok_or_else(|| format!("`{word}` is no kind: {}", Kind::WORDS.join(", ")))?;
            if !self.sources.is_empty() && !code::is_spoken(*kind) {
                return Err(format!("no language here has a `{word}`"));
            }
        }
        Ok(words)
    }

    /// Whether what `one` declares could be in `other`: they are of one package, or both of none,
    /// and so of the one project there is; and where there are layers, in the same.
    #[must_use]
    pub fn together(&self, one: &str, other: &str) -> bool {
        let package = |path: &str| self.packages.of(path).map(|package| package.manifest);
        let place = |path: &str| self.places(path).pop().map(|place| place.instance);
        place(one) == place(other) && package(one) == package(other)
    }

    /// The layers `path` is in, outermost first.
    #[must_use]
    pub fn places(&self, path: &str) -> Vec<Place> {
        let places = &mut self.known.borrow_mut();
        if let Some(known) = places.get(path) {
            return known.clone();
        }
        places.entry(path.to_owned()).or_insert_with(|| files::places(path)).clone()
    }
}
