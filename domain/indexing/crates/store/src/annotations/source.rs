//! Review only the selected lines, a file's exact bytes, or the paths and bytes in a subtree.
use super::input::{Availability, Draft, Scope, SourceRange};
use crate::{database::START_LINE, folders::Folders, tracked};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use hash::Sha256;
use source::{Builtins, Entry, Repository};
use std::{
    collections::BTreeMap,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(super) struct SourceTree<'a> {
    root: &'a Path,
    files: Folders,
    samples: BTreeMap<String, Sample>,
}

enum Sample {
    NeedLines,
    Present { revision: String, bytes: Option<Vec<u8>> },
    Missing,
    Failed(Kind, String),
}

impl Sample {
    fn read(root: &Path, path: &str, keep: bool) -> error::Result<Self> {
        match tracked::read(root, path).map_err(Error::from) {
            Ok(bytes) => Ok(Self::Present {
                revision: Sha256::of(&bytes).to_string(),
                bytes: keep.then_some(bytes),
            }),
            // Git still lists tracked files deleted in the worktree.
            Err(error) if error.kind == Kind::NotFound => Ok(Self::Missing),
            Err(error) => Err(error),
        }
    }

    fn status(&self) -> Result<()> {
        match self {
            Self::Failed(kind, message) => Err(kind.message(message).into()),
            _ => Ok(()),
        }
    }

    fn observe(
        samples: &mut BTreeMap<String, Self>,
        root: &Path,
        path: &str,
        lines: bool,
    ) -> Result<()> {
        let keep = match samples.get(path) {
            Some(Self::NeedLines) => true,
            Some(sample) => return sample.status(),
            None => lines,
        };
        let sample = Self::read(root, path, keep).inspect_err(|error| {
            samples.insert(path.to_owned(), Self::Failed(error.kind, error.message.clone()));
        })?;
        samples.insert(path.to_owned(), sample);
        Ok(())
    }

    fn revision(&self) -> Option<&[u8]> {
        match self {
            Self::Present { revision, .. } => Some(revision.as_bytes()),
            _ => None,
        }
    }
}

impl<'a> SourceTree<'a> {
    pub(super) fn new(root: &'a Path) -> Result<Self> {
        Ok(Inventory::read(root)?.sources)
    }

    pub(super) fn empty(root: &'a Path) -> Self {
        Self { root, files: Folders::default(), samples: BTreeMap::new() }
    }

    // A move to a file or directory can encounter the previous line target first.
    pub(super) fn reserve_lines(&mut self, range: &SourceRange) {
        if range.scope == Scope::Lines {
            self.samples.entry(range.path.clone()).or_insert(Sample::NeedLines);
        }
    }

    pub(super) fn load(&mut self, path: &str, scope: Scope) -> Result<Source> {
        if scope == Scope::Directory {
            return Ok(Source::whole(self.directory(path)?));
        }
        ensure!(
            self.files.contains(path),
            Error::not_found("file is missing, ignored or outside the source tree")
                .field("path", path)
        );
        Sample::observe(&mut self.samples, self.root, path, scope == Scope::Lines)?;
        let Some(Sample::Present { revision, bytes }) = self.samples.get_mut(path) else {
            return Err(tracked::missing().with("path", path).into());
        };
        if scope == Scope::File {
            return Ok(Source::whole(revision.clone()));
        }
        Source::text(revision.clone(), bytes.take().context("missing line evidence")?)
    }

    fn directory(&mut self, path: &str) -> Result<String> {
        for file in self.files.members(path) {
            Sample::observe(&mut self.samples, self.root, file, false)?;
        }
        let mut parts = self
            .files
            .members(path)
            .filter_map(|file| Some([file.as_bytes(), self.samples[file].revision()?]))
            .peekable();
        ensure!(
            parts.peek().is_some(),
            Error::not_found("directory has no visible project files").field("path", path)
        );
        Ok(Sha256::of_parts(parts.flatten()).to_string())
    }
}

// Keep membership separate from revisions. Drop the Git handle and the list of
// exclusions once the candidates have been selected, before encoding or hashing.
pub(super) struct Inventory<'a> {
    pub(super) sources: SourceTree<'a>,
    repository: Repository,
    root: PathBuf,
    excluded: Vec<Entry>,
    targets: BTreeMap<(String, bool), Availability>,
}

impl<'a> Inventory<'a> {
    pub(super) fn read(root: &'a Path) -> Result<Self> {
        let repository = Repository::open(root)?;
        let entries = repository.entries(root)?;
        let selected = Builtins::selection(&entries.all, root)?;
        let files = Folders::from_files(selected.read);
        Ok(Self {
            sources: SourceTree { files, ..SourceTree::empty(root) },
            repository,
            root: root.canonicalize()?,
            excluded: selected.left_out,
            targets: BTreeMap::new(),
        })
    }

    pub(super) fn availability(&mut self, range: &SourceRange) -> Availability {
        let key = (range.path.clone(), range.scope == Scope::Directory);
        if let Some(&known) = self.targets.get(&key) {
            return known;
        }
        let status = self.classify(range);
        self.targets.insert(key, status);
        status
    }

    fn classify(&self, range: &SourceRange) -> Availability {
        if range.scope.validate(&range.path).is_err() {
            return Availability::Unavailable;
        }
        if range.scope == Scope::Directory
            && self.sources.files.members(&range.path).any(|file| self.visible(file, Scope::File))
        {
            return Availability::Active;
        }
        if self.visible(&range.path, range.scope) {
            return Availability::Active;
        }
        Availability::Unavailable
    }

    // Git can silently omit an inaccessible subtree. Keep unreadable
    // targets in review unless an ignore rule explains the omission.
    fn visible(&self, path: &str, scope: Scope) -> bool {
        self.check_path(path, scope).unwrap_or_else(|error| {
            !matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
                && !matches!(self.repository.ignores(&self.root.join(path)), Ok(true))
        })
    }

    // Git lists links, including tracked paths below a replaced directory. Check
    // path components without following links or reading file contents.
    fn check_path(&self, path: &str, scope: Scope) -> std::io::Result<bool> {
        let files = &self.sources.files;
        let listed = files.contains(path);
        let mut current = self.root.clone();
        let target = self.root.join(path);
        for part in Path::new(path) {
            current.push(part);
            let meta = current.symlink_metadata()?;
            if !meta.is_dir() {
                return Ok(listed
                    && scope != Scope::Directory
                    && current == target
                    && meta.is_file());
            }
            if !listed && current != target {
                current.read_dir()?;
            }
        }
        if scope == Scope::Directory {
            self.check_descendants(target)?;
        }
        Ok(false)
    }

    fn check_descendants(&self, directory: PathBuf) -> std::io::Result<()> {
        let mut pending = vec![directory];
        while let Some(dir) = pending.pop() {
            if dir != self.root && self.excluded(&dir)? {
                continue;
            }
            dir.join(".").symlink_metadata()?;
            for entry in dir.read_dir()? {
                let entry = entry?;
                if entry.file_type()?.is_dir() && entry.file_name() != ".git" {
                    pending.push(entry.path());
                }
            }
        }
        Ok(())
    }

    // The source selection preserves repository order. Skip installed trees,
    // ignored directories and nested repositories when checking an empty target.
    fn excluded(&self, dir: &Path) -> std::io::Result<bool> {
        let Some(relative) = dir.strip_prefix(&self.root).ok().and_then(Path::to_str) else {
            return Ok(true);
        };
        let prefix = format!("{relative}/");
        let i = self.excluded.partition_point(|entry| entry.file() < Some(prefix.as_str()));
        Ok(self.excluded.get(i).and_then(Entry::file).is_some_and(|file| file.starts_with(&prefix))
            || self.repository.ignores(dir).map_err(std::io::Error::other)?
            || dir.join(".git").try_exists()?)
    }
}

pub(super) struct Source {
    pub(super) revision: String,
    contents: String,
    starts: Vec<usize>,
}

impl Source {
    fn whole(revision: String) -> Self {
        Self { revision, contents: String::new(), starts: Vec::new() }
    }

    fn text(revision: String, bytes: Vec<u8>) -> Result<Self> {
        ensure!(
            bytes.len() <= 2 * 1024 * 1024 && !bytes.contains(&0),
            Error::failed_precondition("expected a source file up to 2 MiB")
        );
        let contents = String::from_utf8(bytes)
            .context(Error::failed_precondition("expected UTF-8 source"))?;
        Ok(Self::lines(revision, contents))
    }

    fn lines(revision: String, contents: String) -> Self {
        let mut starts = vec![0];
        starts.extend(contents.match_indices('\n').map(|(index, _)| index + 1));
        if starts.last() != Some(&contents.len()) {
            starts.push(contents.len());
        }
        Self { revision, contents, starts }
    }

    pub(super) fn digest(&self, range: &SourceRange) -> Option<String> {
        if range.scope != Scope::Lines {
            return Some(self.revision.clone());
        }
        let start = range.start_line?.checked_sub(1)? as usize;
        let end = range.last()? as usize;
        let text = self.contents.get(*self.starts.get(start)?..*self.starts.get(end)?)?;
        Some(Sha256::of_parts(text.lines().map(str::as_bytes)).to_string())
    }

    pub(super) fn review(&self, input: &Draft, changed: bool) -> Result<String> {
        let range = &input.range;
        if changed {
            input.require_source_revision()?;
        }
        if let Some(expected) = &input.source_revision {
            ensure!(
                *expected == self.revision,
                Error::aborted("source changed since it was read").with_reason("stale_source")
            );
        }
        self.digest(range).with_context(|| {
            let field = if range.start_line.unwrap_or_default() as usize >= self.starts.len() {
                START_LINE
            } else {
                "end_line"
            };
            Error::invalid_argument("selection extends past the file")
                .field(field, "line does not exist")
        })
    }
}
