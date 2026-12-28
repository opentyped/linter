//! A declaration takes precedence over a literal file or line in the same index.
use std::io::ErrorKind;

use anyhow::{Context as _, Result, ensure};
use error::Kind;
use io::RootedError;
use position::Lines;
use source::{Excerpt, Revision};
use store::Directory;

use super::subject::{Subject, current};
use crate::{
    Index,
    answer::{Declaration, Detail, Users},
};

pub(super) fn answer(index: &Index, name: &str) -> Result<Detail> {
    let missing = match Subject::named(index, name) {
        Ok(subject) => return subject.detail(),
        Err(error) if crate::lookup::missing(&error) => error,
        Err(error) => return Err(error),
    };
    let (path, line) = match name.rsplit_once(':') {
        Some((path, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => {
            let line = n.parse::<u32>().ok().filter(|&n| n > 0).context(
                Kind::InvalidArgument.message("expected a positive line after the path"),
            )?;
            (path, Some(Lines::one(line.into())))
        }
        Some(_) => return Err(missing),
        None => (name, None),
    };
    let path = index.root.path(path)?;
    if path.is_empty() || !indexed(index, &path)? {
        return Err(missing);
    }
    file(index, path, line)
}

fn indexed(index: &Index, path: &str) -> Result<bool> {
    let files = index.store.files().find_under(&Directory::from(path.to_owned()))?;
    Ok(files.iter().any(|file| file.path == path))
}

fn file(index: &Index, path: String, line: Option<Lines>) -> Result<Detail> {
    let annotations = current(index, &path, line)?;
    let text = read(index, &path)?;
    let lines = line.unwrap_or_else(|| Lines { first: 1.into(), last: u32::MAX.into() });
    let code = Excerpt::of(&text, lines);
    let range = code
        .range()
        .with_context(|| Kind::NotFound.message(format!("no such line: {path}:{}", lines.first)))?;
    let at = format!("{path}:{}", range.first);
    Ok(Detail {
        declaration: Declaration { at, header: format!("file {path}") },
        path,
        start_line: Some(range.first),
        end_line: Some(range.last),
        source_revision: Revision::of(text.as_bytes()),
        annotations,
        users: Users::new(Vec::new(), Vec::new()),
        uses: Vec::new(),
        code: format!("{code}\n"),
    })
}

/// Match the annotation and expansion limits, including files that grow during a read.
fn read(index: &Index, path: &str) -> Result<String> {
    let unavailable = || {
        Kind::FailedPrecondition
            .message("expected a regular UTF-8 text file up to 2 MiB without links")
    };
    let bytes =
        io::read_rooted(index.root(), path, 2 * 1024 * 1024).map_err(|cause| match cause {
            RootedError::Io(error)
                if !matches!(error.kind(), ErrorKind::NotADirectory | ErrorKind::InvalidInput) =>
            {
                source::read_error(error, path)
            }
            error => anyhow::Error::new(error).context(unavailable()),
        })?;
    ensure!(!bytes.contains(&0), unavailable());
    String::from_utf8(bytes).with_context(unavailable)
}
