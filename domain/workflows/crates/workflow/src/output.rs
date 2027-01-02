//! Output bodies are immutable files. Patches are addresses of two Git snapshots.
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use serde::Serialize;
use serde_json::Value;
use snapshots::Repository;
use std::{
    borrow::Cow,
    fs,
    io::{self, Read, Seek as _, SeekFrom, Write as _},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

/// Bounded UTF-8 output. Follow next until it is absent.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[schema(as=WorkflowPage)]
pub struct Page {
    /// Set to `text` for Markdown. Diffs and structured evidence keep their original response shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// UTF-8 text at the requested offset.
    pub text: String,
    /// Next byte offset, or the end of the output.
    pub next: Option<u64>,
}

impl Page {
    pub(crate) fn read(
        mut source: &mut dyn Read,
        offset: Option<u64>,
        limit: Option<usize>,
    ) -> Result<Self> {
        let start = offset.unwrap_or(0);
        let skipped = io::copy(&mut (&mut source).take(start), &mut io::sink())?;
        ensure!(start == skipped, Error::invalid_argument("offset is past the end"));
        Self::chunk(source, start, limit)
    }

    pub(crate) fn file(path: &Path, offset: Option<u64>, limit: Option<usize>) -> Result<Self> {
        ensure!(path.symlink_metadata()?.is_file(), Error::failed_precondition("invalid output"));
        let mut file = fs::File::open(path)?;
        let start = offset.unwrap_or(0);
        ensure!(start <= file.metadata()?.len(), Error::invalid_argument("offset is past the end"));
        file.seek(SeekFrom::Start(start))?;
        Self::chunk(&mut file, start, limit)
    }

    fn chunk(source: &mut dyn Read, start: u64, limit: Option<usize>) -> Result<Self> {
        let limit = limit.unwrap_or(16384);
        ensure!(
            (4..=65536).contains(&limit),
            Error::invalid_argument("limit must be 4 to 65536 bytes")
        );
        let mut bytes = Vec::new();
        source.take(u64::try_from(limit)? + 1).read_to_end(&mut bytes)?;
        let more = bytes.len() > limit;
        if more {
            bytes.truncate(boundary(&bytes, limit));
        }
        let next = more.then_some(start + u64::try_from(bytes.len())?);
        Ok(Self { kind: None, text: String::from_utf8_lossy(&bytes).into_owned(), next })
    }
}

// The lookahead byte identifies any UTF-8 character crossing this page boundary.
fn boundary(bytes: &[u8], limit: usize) -> usize {
    let mut end = limit;
    while end > 0 && bytes[end] & 0xc0 == 0x80 {
        end -= 1;
    }
    if end == 0 { limit } else { end }
}

pub(crate) fn object_path(root: &Path, digest: &str) -> Result<PathBuf> {
    ensure!(
        digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit()),
        Error::invalid_argument("invalid SHA-256")
    );
    let dir = root.join(store::local::LOCAL).join("outputs");
    ensure!(!dir.is_symlink(), Error::permission_denied("invalid output directory"));
    Ok(dir.join(digest))
}

fn write_object(root: &Path, object: &str, bytes: &[u8]) -> Result<()> {
    let path = object_path(root, object)?;
    let folder = path.parent().context("missing output folder")?;
    fs::create_dir_all(folder)?;
    let mut temp = NamedTempFile::new_in(folder)?;
    temp.write_all(bytes)?;
    if let Err(e) = temp.persist_noclobber(&path) {
        let exists = e.error.kind() == io::ErrorKind::AlreadyExists;
        ensure!(
            exists && path.symlink_metadata()?.is_file() && fs::read(&path)? == bytes,
            Error::failed_precondition("cannot store immutable workflow output")
        );
    }
    Ok(())
}

/// An immutable reference to a Git diff or a content-addressed output.
#[derive(Clone, Serialize, Debug, utoipa::ToSchema)]
pub struct Artifact {
    /// Lookup key for paging.
    pub id: i64,
    /// Assignment-local output name.
    pub name: String,
    /// Text, data, document, annotations or patch.
    pub kind: String,
    /// SHA-256 for stored content or a pair of Git snapshots.
    pub object: String,
    /// Byte count.
    pub size: u64,
}

impl Artifact {
    pub(crate) fn store_json(root: &Path, name: &str, kind: &str, value: &Value) -> Result<Self> {
        let bytes = if kind == "text" {
            Cow::Borrowed(value.as_str().context("text output must be a string")?.as_bytes())
        } else {
            Cow::Owned(serde_json::to_vec(value)?)
        };
        let object = Sha256::of(&bytes).to_string();
        write_object(root, &object, &bytes)?;
        Ok(Self {
            id: 0,
            name: name.into(),
            kind: kind.into(),
            object,
            size: u64::try_from(bytes.len())?,
        })
    }

    pub(crate) fn patch(git: &Repository, name: &str, base: &str, head: &str) -> Result<Self> {
        let size =
            git.changes(base, head)?.stream(false, |src| Ok(io::copy(src, &mut io::sink())?))?;
        Ok(Self {
            id: 0,
            name: name.into(),
            kind: "patch".into(),
            object: format!("{base}..{head}"),
            size,
        })
    }

    pub(crate) fn read_json(&self, root: &Path) -> Result<Value> {
        Self::verified_json(root, &self.object, &self.kind)
    }

    // The same bytes can mean the word `null` or the JSON null value.
    pub(crate) fn verified_json(root: &Path, object: &str, kind: &str) -> Result<Value> {
        let path = object_path(root, object)?;
        ensure!(
            path.symlink_metadata()?.is_file(),
            Error::failed_precondition("invalid workflow output")
        );
        let content = fs::read(path)?;
        ensure!(
            Sha256::of(&content).to_string() == object,
            Error::failed_precondition("workflow output changed since verification")
        );
        if kind == "text" {
            return Ok(Value::String(String::from_utf8(content)?));
        }
        Ok(serde_json::from_slice(&content)?)
    }
}
