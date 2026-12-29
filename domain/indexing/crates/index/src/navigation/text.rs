//! Bounded source reads shared by exact line windows and graph expansion.
use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    io::ErrorKind,
    path::Path,
};

use anyhow::{Context as _, Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use io::RootedError;
use position::Lines;
use source::Revision;
use store::{Declaration, File};

use super::{Item, page};

pub(super) const INVALID_LINE: &str = "line numbers start at 1";
const FILE_BYTES: u64 = 2 * 1024 * 1024;
const READ_BYTES: u64 = 16 * 1024 * 1024;

/// One read budget for all roots and dependencies in a selection.
pub(super) struct Reader<'a> {
    root: &'a Path,
    remaining: u64,
    file_bytes: u64,
    incomplete: bool,
}

impl<'a> Reader<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self { root, remaining: READ_BYTES, file_bytes: FILE_BYTES, incomplete: false }
    }

    /// Each distinct request path is read once, in order of its first occurrence.
    pub(super) fn context(
        &mut self,
        eligible: &[String],
        targets: &[String],
        radius: u32,
    ) -> Result<Vec<Item>> {
        let mut files = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for target in targets {
            let (path, line) = location(target)?;
            if !seen.insert((path, line)) {
                continue;
            }
            let (text, revision) = match files.entry(path) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    ensure!(
                        eligible.iter().any(|item| item == path),
                        FailureKind::NotFound.message("unknown indexed file")
                    );
                    let text = self.read(path)?.with_context(|| unavailable(path))?;
                    let revision = Revision::of(text.as_bytes());
                    entry.insert((text, revision))
                }
            };
            let mut item = Item::file(path, "selected");
            item.target.clone_from(target);
            item.line = Some(line);
            excerpt(&mut item, text, Lines::around(line, radius), page::excerpt)?;
            item.revision = Some(*revision);
            items.push(item);
        }
        Ok(items)
    }

    pub(super) fn select(&mut self, item: &mut Item, one: Option<&Declaration>) -> Result<()> {
        self.attach(item, one)?;
        let text = item.source.as_deref().with_context(|| unavailable(&item.target))?;
        ensure!(
            !text.trim().is_empty(),
            FailureKind::NotFound.message(format!("no source at {}", item.target))
        );
        Ok(())
    }

    pub(super) fn attach(&mut self, item: &mut Item, one: Option<&Declaration>) -> Result<()> {
        let Some(text) = self.read(&item.path)? else {
            return Ok(());
        };
        item.revision = Some(Revision::of(text.as_bytes()));
        let lines = match (one, item.line) {
            (Some(d), _) if d.kind != Kind::File => d.lines,
            (None, Some(n)) => Lines::around(n, 8),
            _ => {
                item.end_line = Some(text.lines().count() as u32);
                item.source = Some(text);
                item.line = Some(1);
                return Ok(());
            }
        };
        excerpt(item, &text, lines, |snippet| snippet.join("\n"))
    }

    /// Never follow a symlink out of the indexed tree or load a growing file without a bound.
    pub(super) fn scan(root: &'a Path) -> Self {
        Self { file_bytes: 1024 * 1024, ..Self::new(root) }
    }

    /// Search only indexed text, including files without a parser. Bound cold reads on a miss.
    pub(super) fn literal(
        mut self,
        files: &[File],
        query: &str,
        limit: usize,
    ) -> Result<(Vec<Item>, bool)> {
        let mut items = Vec::new();
        for (i, file) in files.iter().enumerate() {
            if items.len() >= limit {
                break;
            }
            if i >= 2048 || self.remaining == 0 {
                return Ok((items, true));
            }
            if let Some(text) = self.read(&file.path)? {
                items.extend(matching(file, &text, query).take(limit - items.len()));
            }
        }
        Ok((items, self.incomplete))
    }

    fn read(&mut self, path: &str) -> Result<Option<String>> {
        let limit = self.file_bytes.min(self.remaining);
        let bytes = match io::read_rooted(self.root, path, limit) {
            Ok(bytes) => bytes,
            Err(RootedError::Io(error))
                if !matches!(error.kind(), ErrorKind::NotADirectory | ErrorKind::InvalidInput) =>
            {
                return Err(source::read_error(error, path));
            }
            Err(RootedError::LimitExceeded) => {
                self.incomplete = true;
                // The file grew. The bounded reader consumed the limit and one probe byte.
                self.remaining = self.remaining.saturating_sub(limit + 1);
                return Ok(None);
            }
            Err(RootedError::TooLarge) => {
                self.incomplete = true;
                return Ok(None);
            }
            Err(_) => return Ok(None),
        };
        self.remaining -= bytes.len() as u64;
        if bytes.contains(&0) {
            return Ok(None);
        }
        Ok(String::from_utf8(bytes).ok())
    }
}

/// Require the requested line even if the window still overlaps the end of the file.
fn excerpt(
    item: &mut Item,
    text: &str,
    lines: Lines,
    render: impl FnOnce(&[&str]) -> String,
) -> Result<()> {
    let first = u32::from(lines.first).max(1);
    let snippet = lines.select(text).collect::<Vec<_>>();
    let n = item.line.unwrap_or(first);
    ensure!(
        n >= first && ((n - first) as usize) < snippet.len(),
        FailureKind::NotFound.message(format!("no such line: {}:{n}", item.path))
    );
    item.source = Some(render(&snippet));
    item.line = Some(first);
    item.end_line = Some(first + (snippet.len() as u32 - 1));
    Ok(())
}

fn location(target: &str) -> Result<(&str, u32)> {
    let (path, digits) = target
        .rsplit_once(':')
        .filter(|(path, digits)| {
            !path.is_empty() && digits.len() <= 10 && digits.bytes().all(|b| b.is_ascii_digit())
        })
        .context(FailureKind::InvalidArgument.message("context requires path:line targets"))?;
    let line = digits
        .parse::<u32>()
        .ok()
        .filter(|&n| n > 0)
        .context(FailureKind::InvalidArgument.message(INVALID_LINE))?;
    Ok((path, line))
}

fn unavailable(target: &str) -> error::Error {
    FailureKind::FailedPrecondition.message(format!(
        "cannot expand {target}: expected a regular UTF-8 text file within the read limits"
    ))
}

fn matching<'a>(file: &'a File, text: &'a str, query: &'a str) -> impl Iterator<Item = Item> + 'a {
    (1_u32..).zip(text.lines()).filter(move |(_, raw)| raw.to_lowercase().contains(query)).map(
        move |(line, raw)| Item {
            path: file.path.clone(),
            target: format!("{}:{line}", file.path),
            label: raw.trim().chars().take(160).collect(),
            role: "match".into(),
            source: None,
            revision: None,
            annotations: Vec::new(),
            end_line: None,
            line: Some(line),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{FILE_BYTES, FailureKind, Item, READ_BYTES, Reader, Revision};
    use anyhow::{Context as _, Result};
    use error::Error;
    use std::{fs, path::PathBuf};

    fn directory(case: &str) -> Result<PathBuf> {
        let name = format!("stopslop-text-{case}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path)?;
        Ok(path)
    }

    #[test]
    fn previews_share_bytes() -> Result<()> {
        let root = directory("preview")?;
        let bytes = b"top\r\nfee\r\nlast\r\n";
        fs::write(root.join("a"), bytes)?;
        let mut reader = Reader::new(&root);
        let targets = ["a:1".into(), "a:3".into(), "a:01".into()];
        let items = reader.context(&["a".into()], &targets, 1)?;
        assert_eq!(reader.remaining, READ_BYTES - bytes.len() as u64);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].source.as_deref(), Some("top\nfee"));
        assert_eq!(items[1].source.as_deref(), Some("fee\nlast"));
        assert_eq!((items[1].line, items[1].end_line), (Some(2), Some(3)));
        let mut item = Item::file("a", "selected");
        item.line = Some(2);
        reader.select(&mut item, None)?;
        assert_eq!((item.line, item.end_line), (Some(1), Some(3)));
        assert_eq!(item.revision, Some(Revision::of(bytes)));
        assert!(items.iter().all(|preview| preview.revision == item.revision));
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[test]
    fn limits_and_errors() -> Result<()> {
        let root = directory("limits")?;
        let mut reader = Reader::new(&root);
        fs::write(root.join("large"), vec![b'x'; FILE_BYTES as usize + 1])?;
        assert_eq!(reader.read("large")?, None);
        assert_eq!(reader.remaining, READ_BYTES);
        reader.remaining = 3;
        fs::write(root.join("a"), b"abc")?;
        assert_eq!(reader.read("a")?.as_deref(), Some("abc"));
        assert_eq!(reader.remaining, 0);
        assert_eq!(reader.read("a")?, None);
        let missing = reader.read("missing").unwrap_err();
        assert!(missing.is::<std::io::Error>());
        assert_eq!(Error::from(missing).kind, FailureKind::NotFound);
        let mut reader = Reader::new(&root);
        let beyond = reader.context(&["a".into()], &["a:2".into()], 30);
        let error = Error::from(beyond.err().context("expected a missing line")?);
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.message, "no such line: a:2");
        fs::remove_dir_all(root)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn linked_selections() -> Result<()> {
        use std::os::unix::fs::symlink;

        let root = directory("links")?;
        fs::create_dir(root.join("real"))?;
        fs::write(root.join("real/a"), "private")?;
        fs::write(root.join("other"), "private")?;
        symlink("real", root.join("alias"))?;
        symlink("real/a", root.join("link"))?;
        fs::hard_link(root.join("other"), root.join("hard"))?;
        let mut reader = Reader::new(&root);
        for path in ["alias/a", "link", "hard"] {
            let mut item = Item::file(path, "dependency");
            reader.attach(&mut item, None)?;
            assert!(item.source.is_none() && item.revision.is_none());
            let error = Error::from(reader.select(&mut item, None).unwrap_err());
            assert_eq!(error.kind, FailureKind::FailedPrecondition, "{path}");
            let preview = reader.context(&[path.into()], &[format!("{path}:1")], 0);
            let failed = Error::from(preview.err().context("linked preview")?);
            assert_eq!(failed.kind, FailureKind::FailedPrecondition, "{path}");
        }
        assert_eq!(reader.remaining, READ_BYTES);
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
