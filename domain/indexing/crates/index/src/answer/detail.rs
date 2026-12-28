use std::fmt::{self, Display, Formatter};

use position::Line;
use serde::Serialize;
use source::Revision;

use super::{Callee, Caller, Declaration, Users};

/// One thing in full: what it is, its annotations, its code, what uses it and what it uses.
#[derive(Debug, Serialize)]
pub struct Detail {
    /// What it is.
    #[serde(flatten)]
    pub(crate) declaration: Declaration,
    /// Repository-relative path for an annotation.
    pub(crate) path: String,
    /// Inclusive range of the displayed code, including leading comments and attributes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) start_line: Option<Line>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) end_line: Option<Line>,
    /// Digest of the original file before slicing or numbering its lines.
    pub(crate) source_revision: Revision,
    /// Current annotations on the selected lines.
    pub(crate) annotations: Vec<String>,
    /// What uses it.
    #[serde(rename = "used_by")]
    pub(crate) users: Users<Caller>,
    /// What it uses.
    pub(crate) uses: Vec<Callee>,
    /// Numbered source for a declaration or literal selection. Indexed file headers omit it.
    pub(crate) code: String,
}

impl Display for Detail {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}", self.declaration)?;
        super::annotations::show(f, &self.annotations)?;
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
    use super::{Declaration, Detail, Revision, Users};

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
            users: Users::new(Vec::new(), Vec::new()),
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
