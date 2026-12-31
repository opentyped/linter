//! Exact line ranges for schema and query files without a declaration grammar.
//! A unique opening line lets the reference follow the statement when earlier lines move.
use super::anchor::{Anchor, Location, State, Status};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use source::Revision;
use std::collections::BTreeMap;

pub(super) struct Lines {
    text: Vec<Box<str>>,
    starts: BTreeMap<String, Option<usize>>,
}

impl Lines {
    pub(super) fn read(bytes: &[u8]) -> Result<Self> {
        let text =
            str::from_utf8(bytes).context(Error::invalid_argument("line ranges require UTF-8"))?;
        let text: Vec<_> = text.lines().map(Box::<str>::from).collect();
        let mut starts = BTreeMap::new();
        for (index, line) in text.iter().enumerate() {
            if !line.trim().is_empty() {
                starts
                    .entry(Revision::of(line.as_bytes()).to_string())
                    .and_modify(|first| *first = None)
                    .or_insert(Some(index));
            }
        }
        Ok(Self { text, starts })
    }

    fn digest(&self, start: usize, end: usize) -> Option<String> {
        let lines = self.text.get(start..end)?;
        Some(Revision::of_parts(lines.iter().map(|line| line.as_bytes())).to_string())
    }

    pub(super) fn anchor(&self, location: &Location, line: usize, end: usize) -> Result<Anchor> {
        let start = line - 1;
        let fingerprint = self
            .digest(start, end)
            .context(Error::invalid_argument("range exceeds the source file"))?;
        let header = &self.text[start];
        ensure!(
            !header.trim().is_empty(),
            Error::invalid_argument("start the range on a nonempty line")
        );
        let signature = Revision::of(header.as_bytes()).to_string();
        ensure!(
            self.starts[&signature].is_some(),
            Error::invalid_argument(
                "start the range on a unique line, such as the CREATE TABLE statement"
            )
        );
        Ok(Anchor {
            location: location.clone(),
            fingerprint,
            signature: Some(signature),
            repeated: false,
        })
    }

    pub(super) fn inspect(&self, anchor: &Anchor) -> Status {
        let index = anchor.signature.as_ref().and_then(|key| self.starts.get(key));
        let start = match index {
            None => return Status { state: State::Missing, line: None },
            Some(Some(start)) => *start,
            Some(None) => return Status { state: State::Ambiguous, line: None },
        };
        let digest = self.digest_at(start, &anchor.location);
        Status { state: anchor.compare_digest(digest.as_deref()), line: Some(start + 1) }
    }

    fn digest_at(&self, start: usize, original: &Location) -> Option<String> {
        let span = original.end_line?.checked_sub(original.line?)?;
        self.digest(start, (start + 1).checked_add(span)?)
    }
}
