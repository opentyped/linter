//! Ordered Markdown headings and the rules for recognizing them outside fences.
use super::create::distinct_lines;
use anyhow::{Result, ensure};
use error::{Error, Kind};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema, utoipa::ToSchema,
)]
pub(super) struct TemplateOutline {
    pub(super) description: String,
    pub(super) starter: String,
    pub(super) sections: Vec<String>,
}

pub(super) fn body_error(message: &str) -> Error {
    Error::invalid_argument(message).at("body")
}

impl TemplateOutline {
    pub(super) fn validate_description(&self) -> Result<()> {
        ensure!(
            !self.description.trim().is_empty()
                && self.description.chars().count() <= 1000
                && !self.description.contains('\0'),
            Kind::InvalidArgument
                .message("expected a template description of 1 to 1000 characters")
        );
        Ok(())
    }

    pub(super) fn validate_sections(&self) -> Result<()> {
        ensure!(
            distinct_lines(&self.sections, 256),
            Kind::InvalidArgument
                .message("expected at most 100 distinct section names of 1 to 256 characters")
        );
        Ok(())
    }

    pub(super) fn headings(&self, id: &str, body: &str, require_content: bool) -> Result<()> {
        let mut lines = document_lines(body);
        let Some(Line::Title(heading)) = lines.next() else {
            anyhow::bail!(Kind::InvalidArgument.message("expected # Title"));
        };
        ensure!(!heading[1..].trim().is_empty(), Kind::InvalidArgument.message("expected # Title"));
        ensure!(
            id != "goal" || heading == "# Goal",
            Kind::InvalidArgument.message("expected # Goal")
        );
        self.check_sections(lines, require_content)
    }

    fn check_sections<'a>(
        &self,
        lines: impl Iterator<Item = Line<'a>>,
        require_content: bool,
    ) -> Result<()> {
        let mut required = self.sections.iter();
        let mut lines = lines.filter(|line| !matches!(line, Line::Marker)).peekable();
        while let Some(line) = lines.next() {
            if let Some(name) = line.section(&self.sections)? {
                check_order(name, required.next())?;
                ensure!(
                    !require_content || matches!(lines.peek(), Some(Line::Content)),
                    body_error(&format!("Add content under “{name}”."))
                );
            }
        }
        if let Some(missing) = required.next() {
            anyhow::bail!(body_error(&format!("Add the “{missing}” section.")));
        }
        Ok(())
    }
}

fn check_order(name: &str, expected: Option<&String>) -> Result<()> {
    let Some(next) = expected else {
        anyhow::bail!(body_error(&format!("Remove the duplicate “{name}” section.")));
    };
    ensure!(next == name, body_error(&format!("Place “{next}” before “{name}”.")));
    Ok(())
}

enum Line<'a> {
    Title(&'a str),
    Section(&'a str),
    Marker,
    Content,
}

#[derive(Default)]
struct Fence {
    open: Option<(char, usize)>,
}

impl Fence {
    fn line<'a>(&mut self, raw: &'a str) -> Line<'a> {
        let line = raw.trim_start_matches(' ');
        if raw.len() - line.len() > 3 {
            return Line::Content;
        }
        if let Some((marker, width)) = self.open {
            if line.len() >= width && line.trim_start_matches(marker).is_empty() {
                self.open = None;
                return Line::Marker;
            }
            return Line::Content;
        }
        self.open = Self::opening(line);
        self.open.map_or_else(|| Line::parse(line), |_| Line::Marker)
    }

    fn opening(line: &str) -> Option<(char, usize)> {
        let marker @ ('`' | '~') = line.chars().next()? else { return None };
        let width = line.len() - line.trim_start_matches(marker).len();
        (width >= 3).then_some((marker, width))
    }
}

fn document_lines(body: &str) -> impl Iterator<Item = Line<'_>> {
    let mut fence = Fence::default();
    body.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(move |line| fence.line(line))
}

impl<'a> Line<'a> {
    fn section(self, required: &[String]) -> Result<Option<&'a str>> {
        match self {
            Self::Title(_) => anyhow::bail!(body_error("Use a single title.")),
            Self::Section(name) if required.iter().any(|s| s == name) => Ok(Some(name)),
            _ => Ok(None),
        }
    }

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
