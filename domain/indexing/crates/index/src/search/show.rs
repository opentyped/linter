//! A declaration takes precedence over a literal file or line in the same index.
use std::io::ErrorKind;

use anyhow::{Context as _, Result, ensure};
use error::Kind;
use io::RootedError;
use position::{Line, Lines};
use serde::Serialize;
use source::{Excerpt, Revision};
use std::fmt::{self, Display, Formatter};

use super::{Callee, Caller, Consumers, Declaration, Subject};
use crate::{Index, annotations::Annotations};

/// Match the annotation and expansion limits, including files that grow during a read.
fn read(root: &std::path::Path, path: &str) -> Result<String> {
    let unavailable = || {
        Kind::FailedPrecondition
            .message("expected a regular UTF-8 text file up to 2 MiB without links")
    };
    let bytes = io::read_rooted(root, path, 2 * 1024 * 1024).map_err(|cause| match cause {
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

/// One thing in full: what it is, its annotations, its code, what uses it and what it uses.
#[derive(Debug, Serialize)]
pub struct Detail {
    /// What it is.
    #[serde(flatten)]
    declaration: Declaration,
    /// Repository-relative path for an annotation.
    path: String,
    /// Inclusive range of the displayed code, including leading comments and attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    start_line: Option<Line>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end_line: Option<Line>,
    /// Digest of the original file before slicing or numbering its lines.
    source_revision: Revision,
    /// Current annotations on the selected lines.
    annotations: Vec<String>,
    /// What uses it.
    #[serde(rename = "used_by")]
    users: Consumers<Caller>,
    /// What it uses.
    uses: Vec<Callee>,
    /// Numbered source for a declaration or literal selection. Indexed file headers omit it.
    code: String,
}

impl Display for Detail {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.declaration)?;
        super::output::annotations(f, &self.annotations)?;
        // What it is comes first: what is around it may be more than there is room for.
        f.write_str(&self.code)?;
        self.review(f)?;
        let (certain, maybe) = (self.users.certain(), self.users.maybe());
        list(f, "used by", certain)?;
        list(f, "maybe used by", maybe)?;
        list(f, "uses", &self.uses)
    }
}

impl Detail {
    /// Prefer a declaration, then try a literal file or line only on a name miss.
    pub(super) fn lookup(index: &Index, name: &str) -> Result<Self> {
        let missing = match Subject::named(index, name) {
            Ok(subject) => return Self::of(index, &subject),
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
        if path.is_empty() || !index.store.files().contains(&path)? {
            return Err(missing);
        }
        Self::file(index, path, line)
    }

    fn file(index: &Index, path: String, line: Option<Lines>) -> Result<Self> {
        let notes = Annotations::load(index.root(), [path.as_str()])?;
        let annotations = notes.matching(&path, line).collect();
        let text = read(index.root(), &path)?;
        let lines = line.unwrap_or_else(|| Lines { first: 1.into(), last: u32::MAX.into() });
        let code = Excerpt::of(&text, lines);
        let range = code.range().with_context(|| {
            Kind::NotFound.message(format!("no such line: {path}:{}", lines.first))
        })?;
        let at = format!("{path}:{}", range.first);
        Ok(Self {
            declaration: Declaration { at, header: format!("file {path}") },
            path,
            start_line: Some(range.first),
            end_line: Some(range.last),
            source_revision: Revision::of(text.as_bytes()),
            annotations,
            users: Consumers::new(Vec::new(), Vec::new()),
            uses: Vec::new(),
            code: format!("{code}\n"),
        })
    }

    fn of(index: &Index, subject: &Subject<'_>) -> Result<Self> {
        let one = subject.declaration();
        // The review token must identify exactly the bytes the user saw, including line endings.
        let bytes = index.root.read(&one.path)?;
        let excerpt = (one.kind != graph::Kind::File)
            .then(|| Excerpt::of(&String::from_utf8_lossy(&bytes), one.lines));
        let range = excerpt.as_ref().and_then(Excerpt::range);
        Ok(Self {
            declaration: Declaration::from(one),
            path: one.path.clone(),
            start_line: range.map(|lines| lines.first),
            end_line: range.map(|lines| lines.last),
            source_revision: Revision::of(&bytes),
            annotations: Annotations::load(index.root(), [one.path.as_str()])?.declaration(one),
            users: subject.callers()?,
            uses: subject.callees()?,
            code: excerpt.map_or_else(String::new, |code| format!("{code}\n")),
        })
    }

    fn review(&self, f: &mut Formatter) -> fmt::Result {
        if let (Some(first), Some(last)) = (self.start_line, self.end_line) {
            writeln!(f, "path={} start_line={first} end_line={last}", self.path)?;
        }
        writeln!(
            f,
            "source_revision={} (annotations save --source-revision)",
            self.source_revision
        )?;
        writeln!(f, "For edits, get --revision from `stopslop annotations read ID`.")
    }
}

/// `all` under `heading`, where there are any.
fn list(f: &mut Formatter, heading: &str, all: &[impl Display]) -> fmt::Result {
    if !all.is_empty() {
        writeln!(f, "{heading}:")?;
    }
    all.iter().try_for_each(|one| writeln!(f, "  {one}"))
}

#[cfg(test)]
mod tests {
    use super::{Consumers, Declaration, Detail, Revision};

    #[test]
    fn shows_review_fields() {
        let revision = Revision::of(b"# fee\r\nrun()\r\n");
        let detail = Detail {
            declaration: Declaration { at: "cost:2".into(), header: "function run()".into() },
            path: "cost".into(),
            start_line: Some(1.into()),
            end_line: Some(2.into()),
            source_revision: revision,
            annotations: vec!["fees at 1–2: review".into()],
            users: Consumers::new(Vec::new(), Vec::new()),
            uses: Vec::new(),
            code: "1\t# fee\n2\trun()\n".into(),
        };
        let shown = detail.to_string();
        assert!(shown.starts_with("cost:2  function run()\nannotation: fees at 1–2: review\n"));
        assert!(shown.contains("1\t# fee\n2\trun()\npath=cost start_line=1 end_line=2"));
        assert!(shown.contains(&format!("source_revision={revision}")));
        assert!(shown.contains("annotations save --source-revision"));
        assert!(shown.contains("--revision from `stopslop annotations read ID`"));
    }
}
