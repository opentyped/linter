use super::create::{CreateTemplate, MAX_CHARS};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use serde::{Deserialize, Serialize};
use std::io::Read;

/// Editor prompts and validation limits from the project's template catalog.
#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = DocumentTemplate)]
pub struct Template {
    pub(super) id: String,
    #[serde(flatten)]
    content: Outline,
    max_chars: usize,
    min_files: usize,
    max_files: usize,
    #[serde(alias = "package_allowed")]
    pub(super) folder_allowed: bool,
}

#[derive(Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = TemplateOutline)]
struct Outline {
    description: String,
    starter: String,
    sections: Vec<String>,
}

fn body_error(message: &str) -> Error {
    Error::invalid_argument(message).at("body")
}

impl Template {
    fn outline(
        id: &'static str,
        description: &'static str,
        starter: &'static str,
        sections: &'static [&'static str],
    ) -> Self {
        Self::from_input(CreateTemplate {
            id: id.into(),
            description: description.into(),
            starter: starter.into(),
            sections: sections.iter().map(|s| String::from(*s)).collect(),
            max_chars: None,
        })
    }

    pub(super) fn from_input(input: CreateTemplate) -> Self {
        Self {
            id: input.id,
            content: Outline {
                description: input.description,
                starter: input.starter,
                sections: input.sections,
            },
            max_chars: input.max_chars.unwrap_or(MAX_CHARS),
            min_files: 0,
            max_files: 100,
            folder_allowed: true,
        }
    }

    pub(super) fn named(items: Vec<Self>, id: &str) -> Result<Self> {
        items
            .into_iter()
            .find(|t| t.id == id)
            .context(Kind::NotFound.message("unknown document template"))
    }
    fn note() -> Self {
        Self {
            id: "note".into(),
            content: Outline {
                description: "A short note about one file.".into(),
                starter: String::new(),
                sections: Vec::new(),
            },
            max_chars: 2000,
            min_files: 1,
            max_files: 1,
            folder_allowed: false,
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
        self.validate_target(id, count)?;
        self.validate_markdown(body, true)
    }

    pub(super) fn validate_starter(&self) -> Result<()> {
        self.validate_markdown(&self.content.starter, false)
    }

    fn validate_markdown(&self, body: &str, require_content: bool) -> Result<()> {
        self.text(body)?;
        if !self.content.sections.is_empty() {
            self.content.headings(body, require_content, &self.id)?;
        }
        Ok(())
    }

    fn validate_target(&self, id: &str, count: usize) -> Result<()> {
        ensure!(
            (id == "goal") == (self.id == "goal"),
            Kind::InvalidArgument.message("use id goal for the project goal only")
        );
        ensure!(
            (self.min_files..=self.max_files).contains(&count),
            Kind::InvalidArgument
                .message(format!("expected {} to {} files", self.min_files, self.max_files))
        );
        Ok(())
    }

    fn byte_limit(&self) -> usize {
        self.max_chars.saturating_mul(4)
    }

    fn too_long(&self) -> Error {
        body_error(&format!("Markdown exceeds the {} character limit", self.max_chars))
    }

    pub(super) fn decode(&self, source: impl Read) -> Result<String> {
        let limit = self.byte_limit();
        let mut bytes = Vec::new();
        source
            .take((limit as u64).saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|cause| Error::unavailable("cannot read Markdown input").caused_by(cause))?;
        // The extra byte may start a multibyte character. Check size before decoding it.
        ensure!(bytes.len() <= limit, self.too_long());
        String::from_utf8(bytes).map_err(|cause| {
            body_error("Markdown must be valid UTF-8").caused_by(cause.utf8_error()).into()
        })
    }

    fn text(&self, body: &str) -> Result<()> {
        ensure!(
            body.len() <= self.byte_limit() && body.chars().count() <= self.max_chars,
            self.too_long()
        );
        ensure!(!body.trim().is_empty(), body_error("Markdown cannot be blank"));
        ensure!(!body.contains('\0'), body_error("Remove NUL characters from Markdown"));
        Ok(())
    }
}

impl Outline {
    fn headings(&self, body: &str, require_content: bool, template: &str) -> Result<()> {
        let mut lines = document_lines(body);
        let Some(Line::Title(heading)) = lines.next() else {
            anyhow::bail!(Kind::InvalidArgument.message("expected # Title"));
        };
        ensure!(!heading[1..].trim().is_empty(), Kind::InvalidArgument.message("expected # Title"));
        ensure!(
            template != "goal" || heading == "# Goal",
            Kind::InvalidArgument.message("expected # Goal")
        );
        self.check_sections(lines, require_content)
    }

    fn check_sections<'a>(
        &self,
        lines: impl Iterator<Item = Line<'a>>,
        require_content: bool,
    ) -> Result<()> {
        let mut sections = self.sections.iter();
        let mut pending = false;
        for line in lines {
            match line {
                Line::Title(_) => {
                    anyhow::bail!(Kind::InvalidArgument.message("expected a single title"))
                }
                Line::Section(name) => {
                    let required = self.section_heading(name, pending, &mut sections)?;
                    pending = required && require_content;
                }
                Line::Content => pending = false,
                Line::Marker => {}
            }
        }
        ensure!(
            !pending && sections.next().is_none(),
            Kind::InvalidArgument.message(format!("fill in sections {:?}", self.sections))
        );
        Ok(())
    }

    fn section_heading(
        &self,
        name: &str,
        pending: bool,
        sections: &mut std::slice::Iter<'_, String>,
    ) -> Result<bool> {
        ensure!(!pending, Kind::InvalidArgument.message("empty required section"));
        let required = self.sections.iter().any(|s| s == name);
        ensure!(
            !required || sections.next().map(String::as_str) == Some(name),
            Kind::InvalidArgument.message("unexpected required section order")
        );
        Ok(required)
    }
}

enum Line<'a> {
    Title(&'a str),
    Section(&'a str),
    Marker,
    Content,
}

fn document_lines(body: &str) -> impl Iterator<Item = Line<'_>> {
    let mut fence = None;
    body.lines().map(str::trim_end).filter(|line| !line.is_empty()).map(move |raw| {
        let line = raw.trim_start_matches(' ');
        if raw.len() - line.len() > 3 {
            return Line::Content;
        }
        if let Some((marker, width)) = fence {
            if line.len() >= width && line.trim_start_matches(marker).is_empty() {
                fence = None;
                return Line::Marker;
            }
            return Line::Content;
        }
        if let Some(marker @ ('`' | '~')) = line.chars().next() {
            let width = line.len() - line.trim_start_matches(marker).len();
            if width >= 3 {
                fence = Some((marker, width));
                return Line::Marker;
            }
        }
        Line::parse(line)
    })
}

impl<'a> Line<'a> {
    fn parse(line: &'a str) -> Self {
        let hashes = line.bytes().take_while(|&byte| byte == b'#').count();
        let rest = &line[hashes..];
        if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
            return Line::Content;
        }
        match hashes {
            1 => Line::Title(line),
            2 => Line::Section(rest.trim_start()),
            3..=6 => Line::Marker,
            _ => Line::Content,
        }
    }
}
