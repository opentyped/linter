//! Link graph and flow evidence to working files, declarations or line ranges.

mod anchor;
mod range;
pub use anchor::{Anchor, Location, State, Status};
use std::{collections::BTreeMap, path::Path};

use crate::syntax::{self, Symbol};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use rayon::iter::{IndexedParallelIterator as _, IntoParallelIterator as _, ParallelIterator as _};
use source::{Builtins, Entry, Repository, Revision, Root};

/// Record the selected source without building or refreshing the code index.
///
/// # Errors
/// The path is unavailable, the declaration cannot be parsed, or the selector
/// does not identify exactly one declaration.
pub fn resolve(root: &Path, location: &Location) -> Result<Anchor> {
    location.validate_line()?;
    let root = Root::resolve(root)?;
    let bytes = read(&root, &Repository::open(&root)?, &location.path)?;
    SourceFile::new(bytes).resolve(location, syntax::declarations())
}

// Resolve in request order so the first failure wins. Release each file
// after its last use, even when requests for different paths interleave.
pub(super) fn resolve_all<'a>(
    root: &Path,
    locations: impl ExactSizeIterator<Item = &'a Location> + Clone,
) -> Result<Vec<Anchor>> {
    if locations.len() == 0 {
        return Ok(Vec::new());
    }
    let root = Root::resolve(root)?;
    let repository = Repository::open(&root)?;
    let mut parse = syntax::declarations();
    let mut files: BTreeMap<_, _> = locations
        .clone()
        .enumerate()
        .map(|(i, location)| (location.path.as_str(), (i, None)))
        .collect();
    let mut anchors = Vec::with_capacity(locations.len());
    for (index, location) in locations.enumerate() {
        location.validate_line()?;
        let path = location.path.as_str();
        let (last, cached) = files.entry(path).or_default();
        let source = SourceFile::load(cached, &root, &repository, path)?;
        anchors.push(source.resolve(location, &mut parse)?);
        if index == *last {
            files.remove(path);
        }
    }
    Ok(anchors)
}

struct SourceFile {
    bytes: Vec<u8>,
    file: Option<Anchor>,
    symbols: Option<Vec<Symbol>>,
    lines: Option<range::Lines>,
}

impl SourceFile {
    const fn new(bytes: Vec<u8>) -> Self {
        Self { bytes, file: None, symbols: None, lines: None }
    }

    fn load<'a>(
        cached: &'a mut Option<Self>,
        root: &Path,
        repository: &Repository,
        path: &str,
    ) -> Result<&'a mut Self> {
        match cached {
            Some(source) => Ok(source),
            None => Ok(cached.insert(Self::new(read(root, repository, path)?))),
        }
    }

    fn ranges(&mut self) -> Result<&range::Lines> {
        match &mut self.lines {
            Some(lines) => Ok(lines),
            empty @ None => Ok(empty.insert(range::Lines::read(&self.bytes)?)),
        }
    }

    fn resolve(
        &mut self,
        location: &Location,
        parse: impl FnOnce(&str, &[u8]) -> Result<Vec<Symbol>>,
    ) -> Result<Anchor> {
        match (&location.declaration, location.line, location.end_line) {
            (_, Some(first), Some(last)) => self.ranges()?.anchor(location, first, last),
            (Some(name), _, _) => self.resolve_declaration(location, name, parse),
            _ => Ok(self
                .file
                .get_or_insert_with(|| Anchor::file(&location.path, &self.bytes))
                .clone()),
        }
    }

    fn resolve_declaration(
        &mut self,
        location: &Location,
        name: &str,
        parse: impl FnOnce(&str, &[u8]) -> Result<Vec<Symbol>>,
    ) -> Result<Anchor> {
        let path = &location.path;
        ensure!(!name.trim().is_empty(), Error::invalid_argument("expected a declaration name"));
        let symbols = match &self.symbols {
            Some(symbols) => symbols,
            None => self.symbols.insert(parse(path, &self.bytes)?),
        };
        let selected = location.select(name, symbols)?;
        Anchor::declaration(path, selected, symbols)
    }
}

/// Return statuses in input order, reading and parsing each path at most once.
///
/// # Errors
/// The project root or its Git repository cannot be opened. Individual file
/// and grammar failures are reported in the corresponding statuses.
pub fn inspect(root: &Path, anchors: &[Anchor]) -> Result<Vec<Status>> {
    if anchors.is_empty() {
        return Ok(Vec::new());
    }
    let root = Root::resolve(root)?;
    let repository = Repository::open(&root)?;
    let mut result = vec![Status { state: State::Unavailable, line: None }; anchors.len()];
    inspect_files(&root, repository, by_path(anchors, &mut result));
    Ok(result)
}

#[derive(Default)]
struct AnchorChecks<'a> {
    pairs: Vec<(&'a Anchor, &'a mut Status)>,
    needs_parser: bool,
    needs_lines: bool,
}

impl<'a> AnchorChecks<'a> {
    fn push(&mut self, anchor: &'a Anchor, slot: &'a mut Status) {
        self.needs_parser |= anchor.location.declaration.is_some();
        self.needs_lines |= anchor.location.end_line.is_some();
        self.pairs.push((anchor, slot));
    }

    fn check_file(
        self,
        contents: Result<Vec<u8>>,
        parse: impl FnOnce(&[u8]) -> Result<Vec<Symbol>>,
    ) {
        let bytes = contents.map_err(Error::from);
        let readable = bytes.as_deref().ok();
        // Parser failures affect declaration anchors alone. The file is still readable.
        let symbols = readable.filter(|_| self.needs_parser).and_then(|text| parse(text).ok());
        let lines =
            readable.filter(|_| self.needs_lines).and_then(|text| range::Lines::read(text).ok());
        let digest = bytes.as_ref().map(|source| Revision::of(source).to_string());
        for (anchor, slot) in self.pairs {
            *slot = match (&lines, anchor.location.end_line) {
                (Some(source), Some(_)) => source.inspect(anchor),
                _ => anchor.status(digest.as_deref().map_err(|e| *e), symbols.as_deref()),
            };
        }
    }
}

fn by_path<'a>(
    anchors: &'a [Anchor],
    result: &'a mut [Status],
) -> BTreeMap<&'a str, AnchorChecks<'a>> {
    let mut groups = BTreeMap::<_, AnchorChecks<'_>>::new();
    for (anchor, slot) in anchors.iter().zip(result) {
        groups.entry(anchor.location.path.as_str()).or_default().push(anchor, slot);
    }
    groups
}

// Each parser loads its own grammars. Only large sets of declarations
// justify additional parsers. If a pool cannot start, inspect on the caller.
fn parser_pool(files: usize) -> Option<rayon::ThreadPool> {
    const FILES_PER_PARSER: usize = 32;
    const MAX_PARSERS: usize = 4;
    let workers = (files / FILES_PER_PARSER).min(MAX_PARSERS);
    if workers < 2 {
        return None;
    }
    rayon::ThreadPoolBuilder::new().num_threads(workers).build().ok()
}

fn inspect_files(root: &Path, repository: Repository, groups: BTreeMap<&str, AnchorChecks<'_>>) {
    use std::sync::{Mutex, PoisonError};

    let pool = parser_pool(groups.values().filter(|checks| checks.needs_parser).count());
    let repository = Mutex::new(repository);
    let inspect = |files: Vec<(&str, AnchorChecks<'_>)>| {
        let mut parse = syntax::declarations();
        for (path, checks) in files {
            // Release the shared Git handle before parsing the file.
            let contents =
                read(root, &repository.lock().unwrap_or_else(PoisonError::into_inner), path);
            checks.check_file(contents, |bytes| parse(path, bytes));
        }
    };
    let files: Vec<_> = groups.into_iter().collect();
    if let Some(pool) = pool {
        let size = files.len().div_ceil(pool.current_num_threads());
        pool.install(|| files.into_par_iter().chunks(size).for_each(inspect));
    } else {
        inspect(files);
    }
}

fn relative(path: &str) -> Result<()> {
    let unsafe_part =
        |part: &str| matches!(part, "" | "." | "..") || part.eq_ignore_ascii_case(".git");
    ensure!(
        !path.contains(['\\', ':'])
            && !path.chars().any(char::is_control)
            && !path.split('/').any(unsafe_part)
            && !store::local::is_internal(Path::new(path)),
        Error::invalid_argument("expected a project-relative source path")
    );
    Ok(())
}

// Do not consult nested ignore or installation files through a directory link.
fn validate(root: &Path, path: &str) -> Result<()> {
    relative(path)?;
    for (part, _) in path.match_indices('/') {
        let directory = root.join(&path[..part]);
        let meta = directory.symlink_metadata().map_err(|error| source::read_error(error, path))?;
        ensure!(
            meta.is_dir() && !directory.join(".git").try_exists()?,
            Error::failed_precondition("source path crosses a link or nested repository")
        );
    }
    Ok(())
}

fn read(root: &Path, repository: &Repository, path: &str) -> Result<Vec<u8>> {
    validate(root, path)?;
    ensure!(
        !repository.ignores(&root.join(path))?
            && !Builtins::selection(&[Entry::File(path.into())], root)?.read.is_empty(),
        Error::failed_precondition("source file is ignored or installed").with("path", path)
    );
    source::read_source(root, path)?.with_context(|| {
        Error::failed_precondition("expected a regular source file without links")
            .with("path", path)
    })
}
