//! Link graph evidence to a file or a declaration in the current working tree.

use std::{collections::BTreeMap, path::Path};

use crate::syntax::{self, Symbol};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use source::{Builtins, Entry, Repository, Revision, Root};

/// A file or a declaration to attach to a graph item.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Location {
    /// Project-relative file path, with slash separators.
    pub path: String,
    /// Declaration name, e.g. `Shelf.reserve`. Omit to anchor the whole file.
    pub declaration: Option<String>,
    /// One-based declaration start line to select among overloads.
    #[schemars(range(min = 1))]
    pub line: Option<usize>,
}

/// The reviewed source. Inspection never updates this record.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// Project-relative file path.
    pub path: String,
    /// Full name including enclosing declarations, absent for a file.
    pub declaration: Option<String>,
    /// Original one-based declaration start line, absent for a file.
    pub line: Option<usize>,
    /// SHA-256 of the file or the selected declaration and its attributes.
    pub fingerprint: String,
    /// Digest of the enclosing scopes, declaration kind and overload signature.
    pub signature: Option<String>,
    /// Whether another declaration had the same signature when reviewed.
    pub repeated: bool,
}

/// How the working tree compares with the reviewed source.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The reviewed bytes are still present, possibly at a different line.
    Current,
    /// The file or declaration has been edited.
    Changed,
    /// The file or the selected declaration no longer exists.
    Missing,
    /// Several declarations could be the one reviewed.
    Ambiguous,
    /// The source is excluded, unreadable or cannot be parsed.
    Unavailable,
}

/// A live observation of an anchor.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, utoipa::ToSchema,
)]
pub struct Status {
    /// Result of comparing the current source with the anchor.
    pub state: State,
    /// Current one-based start line, only for an identified declaration.
    pub line: Option<usize>,
}

impl Location {
    fn select<'a>(&self, name: &str, symbols: &'a [Symbol]) -> Result<&'a Symbol> {
        let name = name.replace("::", ".");
        let mut candidates = symbols
            .iter()
            .filter(|item| {
                item.matches(&name) && self.line.is_none_or(|number| number == item.line)
            })
            .peekable();
        let item = candidates.next().with_context(|| {
            Error::not_found(format!("no matching declaration for {name} in {}", self.path))
        })?;
        if candidates.peek().is_some() {
            let options = std::iter::once(item)
                .chain(candidates)
                .take(6)
                .map(|symbol| format!("{} at line {}", symbol.name, symbol.line))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Error::invalid_argument(format!(
                "ambiguous declaration in {}. Supply a qualified name and start line from {options}", self.path
            )).into());
        }
        Ok(item)
    }
}

/// Record the selected source without building or refreshing the code index.
///
/// # Errors
/// The path is unavailable, the declaration cannot be parsed, or the selector
/// does not identify exactly one declaration.
pub fn resolve(root: &Path, location: &Location) -> Result<Anchor> {
    let Location { path, declaration, line } = location;
    ensure!(
        line.is_none() || (declaration.is_some() && *line != Some(0)),
        Error::invalid_argument("line requires a declaration and must start at 1")
    );
    let root = Root::resolve(root)?;
    let bytes = read(&root, &Repository::open(&root)?, path)?;
    let Some(name) = declaration else { return Ok(Anchor::file(path, &bytes)) };
    ensure!(!name.trim().is_empty(), Error::invalid_argument("expected a declaration name"));
    let symbols = syntax::declarations()(path, &bytes)?;
    let selected = location.select(name, &symbols)?;
    Anchor::declaration(path, selected, &symbols)
}

/// Check each anchor in input order, reading and parsing each path at most once.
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
    let mut parse = syntax::declarations();
    for (path, group) in by_path(anchors, &mut result) {
        let contents = read(&root, &repository, path);
        observe(group, contents, |bytes| parse(path, bytes));
    }
    Ok(result)
}

type Group<'a> = Vec<(&'a Anchor, &'a mut Status)>;

fn by_path<'a>(anchors: &'a [Anchor], result: &'a mut [Status]) -> BTreeMap<&'a str, Group<'a>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (anchor, slot) in anchors.iter().zip(result) {
        groups.entry(anchor.path.as_str()).or_default().push((anchor, slot));
    }
    groups
}

fn observe(
    group: Group<'_>,
    contents: Result<Vec<u8>>,
    parse: impl FnOnce(&[u8]) -> Result<Vec<Symbol>>,
) {
    let bytes = contents.map_err(Error::from);
    let needed = group.iter().any(|(anchor, _)| anchor.declaration.is_some());
    // Parser failures affect declaration anchors alone. The file is still readable.
    let symbols = bytes.as_deref().ok().filter(|_| needed).and_then(|text| parse(text).ok());
    let digest = bytes.map(|source| Revision::of(&source).to_string());
    for (anchor, slot) in group {
        *slot = anchor.status(digest.as_deref(), symbols.as_deref());
    }
}

impl Status {
    fn identify<'a>(mut matches: impl Iterator<Item = &'a Symbol>, state: State) -> Option<Self> {
        let item = matches.next()?;
        if matches.next().is_some() {
            return Some(Self { state: State::Ambiguous, line: None });
        }
        Some(Self { state, line: Some(item.line) })
    }
}

impl Anchor {
    fn file(path: &str, bytes: &[u8]) -> Self {
        Self {
            path: path.to_owned(),
            declaration: None,
            line: None,
            fingerprint: Revision::of(bytes).to_string(),
            signature: None,
            repeated: false,
        }
    }

    fn declaration(path: &str, item: &Symbol, symbols: &[Symbol]) -> Result<Self> {
        let peers = symbols.iter().filter(|other| other.signature == item.signature);
        let exact = peers.clone().filter(|other| other.fingerprint == item.fingerprint);
        ensure!(exact.count() == 1, Error::invalid_argument("ambiguous identical declarations"));
        Ok(Self {
            path: path.to_owned(),
            declaration: Some(item.name.clone()),
            line: Some(item.line),
            fingerprint: item.fingerprint.clone(),
            signature: Some(item.signature.clone()),
            repeated: peers.count() > 1,
        })
    }

    fn status(&self, digest: Result<&str, &Error>, symbols: Option<&[Symbol]>) -> Status {
        let state = match (digest, symbols) {
            (Err(error), _) if error.kind == Kind::NotFound => State::Missing,
            (Ok(hash), _) if self.declaration.is_none() => {
                if self.fingerprint == hash {
                    State::Current
                } else {
                    State::Changed
                }
            }
            (_, Some(items)) => return self.compare(items),
            _ => State::Unavailable,
        };
        Status { state, line: None }
    }

    // A former line can now belong to any overload. Match the original bytes
    // first, then accept an edit only under a unique, stable signature.
    fn compare(&self, symbols: &[Symbol]) -> Status {
        let candidates = symbols.iter().filter(|symbol| {
            self.declaration.as_ref() == Some(&symbol.name)
                && self.signature.as_ref() == Some(&symbol.signature)
        });
        let exact = candidates.clone().filter(|item| item.fingerprint == self.fingerprint);
        if let Some(current) = Status::identify(exact, State::Current) {
            return current;
        }
        Status::identify(candidates, State::Changed)
            .filter(|status| !self.repeated || status.state == State::Ambiguous)
            .unwrap_or(Status { state: State::Missing, line: None })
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
