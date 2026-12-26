use anyhow::{Context as _, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct Template {
    pub(super) id: String,
    description: String,
    starter: String,
    sections: Vec<String>,
    max_chars: usize,
    min_files: usize,
    max_files: usize,
    pub(super) package_allowed: bool,
}

impl Template {
    fn outline(
        id: &'static str,
        description: &'static str,
        starter: &'static str,
        sections: &'static [&'static str],
    ) -> Self {
        Self {
            id: id.into(),
            description: description.into(),
            starter: starter.into(),
            sections: sections.iter().map(|s| String::from(*s)).collect(),
            max_chars: 100_000,
            min_files: 0,
            max_files: 100,
            package_allowed: true,
        }
    }

    pub(super) fn named(items: Vec<Self>, id: &str) -> Result<Self> {
        items.into_iter().find(|t| t.id == id).context("unknown document template")
    }

    fn note() -> Self {
        Self {
            id: "note".into(),
            description: "A short note about one file.".into(),
            starter: String::new(),
            sections: Vec::new(),
            max_chars: 2000,
            min_files: 1,
            max_files: 1,
            package_allowed: false,
        }
    }
}

pub(super) fn defaults() -> [Template; 6] {
    [
        Template::note(),
        Template::outline(
            "goal",
            "The project's purpose and boundaries.",
            "# Goal\n\n## Principles\n\n## Not doing\n",
            &["Principles", "Not doing"],
        ),
        Template::outline(
            "objective",
            "A verifiable outcome.",
            "# Title\n\n## Outcome\n\n## Acceptance\n",
            &["Outcome", "Acceptance"],
        ),
        Template::outline(
            "requirements",
            "Inputs, outputs, constraints and exclusions.",
            "# Requirements\n\n## What it is given\n\n## What it gives back\n\n## Rules\n\n## No requirements\n",
            &["What it is given", "What it gives back", "Rules", "No requirements"],
        ),
        Template::outline(
            "concepts",
            "Responsibilities, composition, dependency order and design decisions.",
            "# Concepts\n\n## 1. The concepts\n\n## 2. How the smaller make the larger\n\n## 3. The order\n\n## 4. Main flows\n\n## 5. Where cases differ\n\n## Decided\n",
            &[
                "1. The concepts",
                "2. How the smaller make the larger",
                "3. The order",
                "4. Main flows",
                "5. Where cases differ",
                "Decided",
            ],
        ),
        Template::outline(
            "process",
            "A repeatable procedure.",
            "# Title\n\n## Steps\n\n## Checks\n",
            &["Steps", "Checks"],
        ),
    ]
}
impl Template {
    pub(super) fn validate(&self, id: &str, count: usize, body: &str) -> Result<()> {
        ensure!((id == "goal") == (self.id == "goal"), "use id goal for the project goal only");
        ensure!(
            (self.min_files..=self.max_files).contains(&count),
            "expected {} to {} files",
            self.min_files,
            self.max_files
        );
        self.text(body)?;
        if !self.sections.is_empty() {
            self.headings(body)?;
        }
        Ok(())
    }

    fn text(&self, body: &str) -> Result<()> {
        ensure!(
            body.len() <= 4 * self.max_chars
                && body.chars().count() <= self.max_chars
                && !body.trim().is_empty()
                && !body.contains('\0'),
            "expected 1 to {} characters",
            self.max_chars
        );
        Ok(())
    }

    fn headings(&self, body: &str) -> Result<()> {
        let mut lines = prose(body);
        let heading = lines.next().unwrap_or_default();
        ensure!(
            heading.strip_prefix("# ").is_some_and(|s| !s.trim().is_empty()),
            "expected # Title"
        );
        ensure!(self.id != "goal" || heading == "# Goal", "expected # Goal");
        self.check_sections(lines)
    }

    fn check_sections<'a>(&self, lines: impl Iterator<Item = &'a str>) -> Result<()> {
        let mut sections = self.sections.iter().map(String::as_str);
        let mut pending = false;
        for line in lines {
            if let Some(name) = line.strip_prefix("## ") {
                ensure!(!pending, "empty required section before {name}");
                pending = self.sections.iter().any(|s| s == name);
                ensure!(!pending || sections.next() == Some(name), "unexpected section {name}");
            } else {
                ensure!(!line.starts_with("# "), "expected a single title");
                pending = false;
            }
        }
        ensure!(!pending && sections.next().is_none(), "fill in sections {:?}", self.sections);
        Ok(())
    }
}

fn prose(body: &str) -> impl Iterator<Item = &str> {
    let mut fence = None;
    body.lines().map(str::trim).filter(move |&line| {
        if let Some(marker) = fence {
            if line == marker {
                fence = None;
            }
            return false;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            fence = Some(&line[..3]);
        }
        !line.is_empty()
    })
}
