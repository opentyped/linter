//! Project resources under `.stopslop/`. Reads never initialize the project.
//! Writers hold a collection lock through the read, validation and publication.
//! A temporary file beside the destination keeps replacement on one filesystem.
use anyhow::{Context as _, Result, ensure};
use error::Error;
use flate2::{Compression, GzBuilder, bufread::MultiGzDecoder};
use io::RootedError;
use std::{
    fs::{self, File},
    io::{ErrorKind, Read as _, Write as _, copy},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

/// Catalog definitions and template requirements are checked under one lock.
pub const CATALOG_LOCK: &str = "catalog.lock";
/// Reason shared by writers when the reviewed data has changed.
pub const STALE_REVISION: &str = "stale_revision";
const LIMIT: u64 = 64 * 1024 * 1024;

/// Generate a positive 52-bit resource ID that remains exact in a binary64 number.
/// Check for an existing resource under the collection lock before using it.
///
/// # Errors
/// When the operating system cannot provide random bytes.
pub fn random_id() -> Result<i64> {
    loop {
        let bits = getrandom::u64().map_err(|e| anyhow::anyhow!("random resource id: {e}"))?;
        let id = i64::try_from(bits >> 12)?;
        if id > 0 {
            return Ok(id);
        }
    }
}

fn component(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
        && !name.eq_ignore_ascii_case(".git")
}

fn validate(path: &str) -> Result<()> {
    let mut parts = path.split('/');
    ensure!(
        parts.next() == Some(crate::local::PROJECT) && parts.all(component),
        Error::invalid_argument("expected a relative path under .stopslop")
    );
    Ok(())
}

// Check each component before descending, including on first publication.
fn directory(root: &Path, relative: &str, create: bool) -> Result<Option<PathBuf>> {
    let mut path = root.to_owned();
    for part in relative.split('/') {
        path.push(part);
        if !ensure_directory(&path, create)? {
            return Ok(None);
        }
    }
    Ok(Some(path))
}

fn ensure_directory(path: &Path, create: bool) -> Result<bool> {
    if create {
        match fs::create_dir(path) {
            Ok(()) => return Ok(true),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    match path.symlink_metadata() {
        Ok(info) if info.is_dir() => Ok(true),
        Ok(_) => Err(Error::failed_precondition("expected a project directory").into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

/// Prepare ignored local storage and take an exclusive project lock.
/// Use a single filename such as `skills.lock`. Drop the returned file to unlock.
///
/// # Errors
/// Invalid name, unsafe storage or an operating system lock failure.
pub fn lock(root: &Path, name: &str) -> Result<File> {
    ensure!(component(name), Error::invalid_argument("expected a lock file name"));
    // A lock on the resource itself would be lost on atomic replacement.
    let local = crate::local::runtime(root)?;
    let path = local.join(name);
    let lock = match File::create_new(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            ensure!(path.symlink_metadata()?.is_file(), Error::failed_precondition("invalid lock"));
            File::options().read(true).write(true).open(path)?
        }
        Err(e) => return Err(e.into()),
    };
    lock.lock()?;
    Ok(lock)
}

/// List sorted resource names relative to a project folder, stripping the suffix.
/// For example, `.stopslop/skills` and `.yml` yield `review` for `review.yml`.
/// Recursive names use forward slashes. A missing directory yields an empty list.
///
/// # Errors
/// Invalid path, non-regular resource, unreadable directory or non-UTF-8 name.
pub fn names(root: &Path, folder: &str, suffix: &str, recursive: bool) -> Result<Vec<String>> {
    validate(folder)?;
    let Some(base) = directory(root, folder, false)? else { return Ok(Vec::new()) };
    let mut pending = vec![base.clone()];
    let mut names = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in dir.read_dir()? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.extend(recursive.then_some(path));
                continue;
            }
            let relative = path.strip_prefix(&base)?.to_str().context("non-UTF-8 resource name")?;
            if let Some(name) = relative.strip_suffix(suffix) {
                ensure!(kind.is_file(), Error::failed_precondition("expected a regular file"));
                names.push(name.replace(std::path::MAIN_SEPARATOR, "/"));
            }
        }
    }
    names.sort();
    Ok(names)
}

fn read(root: &Path, path: &str) -> Result<Option<Vec<u8>>> {
    validate(path)?;
    match io::read_rooted(root, path, LIMIT) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(RootedError::Io(e)) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow::Error::new(e).context(format!("cannot read {path}"))),
    }
}

fn check_size(size: u64) -> Result<()> {
    ensure!(size <= LIMIT, Error::invalid_argument("resource too large"));
    Ok(())
}

fn decompress(bytes: &[u8]) -> Result<String> {
    let mut text = String::new();
    MultiGzDecoder::new(bytes).take(LIMIT + 1).read_to_string(&mut text)?;
    check_size(text.len() as u64)?;
    Ok(text)
}

#[derive(Debug)]
enum Encoding {
    Plain,
    // Keep the original bytes for comparison, even if another writer only recompressed them.
    Gzip(Option<Vec<u8>>),
}

impl Encoding {
    fn write(&self, file: &mut File, text: &str) -> Result<()> {
        match self {
            Self::Plain => file.write_all(text.as_bytes())?,
            Self::Gzip(_) => {
                let gzip =
                    GzBuilder::new().mtime(0).buf_read(text.as_bytes(), Compression::default());
                check_size(copy(&mut gzip.take(LIMIT + 1), file)?)?;
            }
        }
        Ok(())
    }
}

/// A UTF-8 project file and its contents at the time it was opened.
/// For edits, acquire [`lock`] before opening and hold it through publication.
#[derive(Debug)]
pub struct Resource<'a> {
    root: &'a Path,
    path: String,
    text: Option<String>,
    encoding: Encoding,
}

impl<'a> Resource<'a> {
    /// Read a project-relative file such as `.stopslop/skills/review.yml`.
    /// An absent file can be created with [`Self::save`].
    ///
    /// # Errors
    /// Invalid path, unsafe links, unreadable file or contents over 64 MiB.
    pub fn open(root: &'a Path, path: impl Into<String>) -> Result<Self> {
        let path = path.into();
        let text = read(root, &path)?.map(String::from_utf8).transpose()?;
        Ok(Self { root, path, text, encoding: Encoding::Plain })
    }

    /// Open a gzip resource as UTF-8 text. Saves use gzip without a timestamp.
    /// An absent file can be created with [`Self::save`].
    ///
    /// # Errors
    /// As for [`Self::open`], plus malformed gzip or decoded contents over 64 MiB.
    pub fn open_gzip(root: &'a Path, path: impl Into<String>) -> Result<Self> {
        let path = path.into();
        let bytes = read(root, &path)?;
        let text = bytes.as_deref().map(decompress).transpose()?;
        Ok(Self { root, path, text, encoding: Encoding::Gzip(bytes) })
    }

    /// Exact text at open time, or `None` if the resource was absent.
    #[must_use]
    pub fn current(&self) -> Option<&str> {
        self.text.as_deref()
    }

    // Also detect edits from outside the application during validation.
    fn compare(&self) -> Result<()> {
        let expected = match &self.encoding {
            Encoding::Plain => self.current().map(str::as_bytes),
            Encoding::Gzip(bytes) => bytes.as_deref(),
        };
        ensure!(
            read(self.root, &self.path)?.as_deref() == expected,
            Error::aborted(format!("outdated revision for {}", self.path))
                .with_reason(STALE_REVISION)
        );
        Ok(())
    }

    /// Delete the resource if it still matches the opened version.
    ///
    /// # Errors
    /// Changed, missing or inaccessible resource.
    pub fn remove(self) -> Result<()> {
        self.compare()?;
        ensure!(self.text.is_some(), Error::not_found(format!("missing {}", self.path)));
        fs::remove_file(self.root.join(self.path))?;
        Ok(())
    }

    /// Atomically create or replace the file after comparing the opened version.
    ///
    /// # Errors
    /// Changed file, unsafe path, oversized contents or failed publication.
    pub fn save(self, text: &str) -> Result<()> {
        check_size(text.len() as u64)?;
        if self.current() == Some(text) {
            return self.compare();
        }
        let (parent, _) = self.path.rsplit_once('/').context("missing resource directory")?;
        let dir = directory(self.root, parent, true)?.context("missing resource directory")?;
        let mut file = NamedTempFile::new_in(dir)?;
        self.encoding.write(file.as_file_mut(), text)?;
        file.as_file().sync_all()?;
        self.compare()?;
        let path = self.root.join(self.path);
        if self.text.is_none() {
            file.persist_noclobber(path)?;
        } else {
            file.persist(path)?;
        }
        Ok(())
    }
}
