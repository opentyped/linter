use serde::Serialize;
use source::Revision;
use store::Declaration;

#[derive(Serialize, Clone, utoipa::ToSchema)]
#[schema(as = CodeItem)]
pub(super) struct Item {
    #[serde(skip)]
    pub(super) path: String,
    pub(super) target: String,
    pub(super) label: String,
    pub(super) role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(super) line: Option<u32>,
    /// Inclusive final line of the selection before source pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(super) end_line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(super) source: Option<String>,
    /// SHA-256 of the complete source file before clipping or line splitting.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, nullable = false, pattern = "^[0-9a-f]{64}$")]
    pub(super) revision: Option<Revision>,
}

/// Keep owners visible when two packages or types expose the same method.
fn signature(d: &Declaration) -> String {
    let mut label = d.signature.clone();
    if d.qualified() != d.name && !d.name.is_empty() {
        let needle = format!(" {}", d.name);
        if let Some(at) = label.find(&needle) {
            let start = at + 1;
            label.replace_range(start..start + d.name.len(), d.qualified());
        }
    }
    bounded(label)
}

fn bounded(mut label: String) -> String {
    if label.len() > 640 {
        label.truncate(label.floor_char_boundary(640));
        label.push('…');
    }
    label
}

impl Item {
    pub(super) fn declaration(d: &Declaration, role: &str) -> Self {
        if d.kind == graph::Kind::File {
            return Self::file(&d.path, role);
        }
        Self {
            path: d.path.clone(),
            target: d.place(),
            label: signature(d),
            role: role.into(),
            line: Some(d.body.first.into()),
            end_line: None,
            source: None,
            revision: None,
        }
    }

    pub(super) fn file(path: &str, role: &str) -> Self {
        Self {
            path: path.into(),
            target: path.into(),
            label: path.into(),
            role: role.into(),
            source: None,
            revision: None,
            line: None,
            end_line: None,
        }
    }

    fn estimated_bytes(&self) -> usize {
        // A revision adds 64 hex digits and 14 bytes of JSON framing.
        let revision = if self.revision.is_some() { 78 } else { 0 };
        self.target.len()
            + self.label.len()
            + self.source.as_ref().map_or(0, String::len)
            + self.path.len()
            + revision
            + 94
    }

    fn chunks(mut self) -> Vec<Self> {
        let Some(source) = self.source.take() else { return vec![self] };
        if source.len() <= CHUNK {
            self.source = Some(source);
            return vec![self];
        }
        self.split_source(&source)
    }

    fn split_source(mut self, mut rest: &str) -> Vec<Self> {
        let mut chunks = Vec::new();
        while !rest.is_empty() {
            let cut = boundary(rest);
            let (part, tail) = rest.split_at(cut);
            chunks.push(Self { source: Some(part.into()), ..self.clone() });
            self.line = self.line.map(|n| n.saturating_add(part.matches('\n').count() as u32));
            rest = tail;
        }
        chunks
    }
}

const CHUNK: usize = 16000;

/// Fit every requested line in one chunk so pagination cannot separate the target from its context.
pub(super) fn excerpt(lines: &[&str]) -> String {
    // A final empty line needs its own terminator to remain visible.
    let trailing = lines.last() == Some(&"");
    let breaks = lines.len().saturating_sub(1) + usize::from(trailing);
    let limit = line_limit(lines, CHUNK - breaks);
    let mut source = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            source.push('\n');
        }
        if line.len() > limit {
            source.push_str(&line[..line.floor_char_boundary(limit - '…'.len_utf8())]);
            source.push('…');
        } else {
            source.push_str(line);
        }
    }
    if trailing {
        source.push('\n');
    }
    source
}

/// Share the remaining space among lines too long to fit in full.
fn line_limit(lines: &[&str], mut remaining: usize) -> usize {
    let mut widths = lines.iter().map(|line| line.len()).collect::<Vec<_>>();
    widths.sort_unstable();
    for (i, width) in widths.into_iter().enumerate() {
        let share = remaining / (lines.len() - i);
        if width > share {
            return share;
        }
        remaining -= width;
    }
    CHUNK
}

/// Prefer whole lines, including when a single line spans multiple pages.
fn boundary(rest: &str) -> usize {
    if rest.len() <= CHUNK {
        return rest.len();
    }
    let end = rest.floor_char_boundary(CHUNK);
    rest[..end].rfind('\n').map_or(end, |n| n + 1)
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = CodeGroup)]
struct Group {
    path: String,
    items: Vec<Item>,
}

/// A bounded page of declarations grouped by source file.
#[derive(Default, Serialize, utoipa::ToSchema)]
#[schema(as = CodePage)]
pub struct Page {
    files: Vec<Group>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    next: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(super) notice: Option<&'static str>,
}

impl Page {
    /// Whether this page contains no matching files.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub(super) fn outline(items: Vec<Item>, offset: Option<usize>) -> Self {
        Self::new(items, offset.unwrap_or_default(), 100, 12000)
    }

    pub(super) fn source(items: Vec<Item>, offset: Option<usize>, limited: bool) -> Self {
        let mut page = Self::new(items, offset.unwrap_or_default(), 150, 24000);
        if limited {
            page.notice = Some(
                "Some dependencies have signatures only due to traversal or file size limits. Expand their targets separately.",
            );
        }
        page
    }

    pub(super) fn new(items: Vec<Item>, start: usize, count: usize, mut budget: usize) -> Self {
        let mut page = Self::default();
        for (i, item) in items.into_iter().flat_map(Item::chunks).enumerate().skip(start) {
            let size = item.estimated_bytes();
            if i > start && (i - start >= count || size > budget) {
                page.next = Some(i);
                break;
            }
            budget = budget.saturating_sub(size);
            page.push(item);
        }
        page
    }

    fn push(&mut self, item: Item) {
        if let Some(group) = self.files.iter_mut().find(|g| g.path == item.path) {
            group.items.push(item);
        } else {
            self.files.push(Group { path: item.path.clone(), items: vec![item] });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CHUNK, Item, Page, excerpt};

    #[test]
    fn excerpt_preserves_exact_fits_and_final_blank_lines() {
        let full = "x".repeat(CHUNK);
        assert!(excerpt(&[&full]) == full);
        assert_eq!(excerpt(&["before", ""]), "before\n\n");
        let clipped = excerpt(&[&full, "focus", ""]);
        assert!(clipped.len() <= CHUNK);
        assert!(clipped.ends_with("…\nfocus\n\n"));
    }

    #[test]
    fn continuation_preserves_unicode_and_line_numbers() {
        let mut item = Item::file("demo.rs", "selected");
        let source = "αβγ\n".repeat(7000);
        item.source = Some(source.clone());
        item.line = Some(12);
        let mut next = Some(0);
        let mut whole = String::new();
        while let Some(offset) = next {
            let page = Page::new(vec![item.clone()], offset, 1, 24000);
            let chunk = &page.files[0].items[0];
            assert_eq!(chunk.line, Some(12 + whole.matches('\n').count() as u32));
            whole.push_str(chunk.source.as_deref().unwrap_or_default());
            next = page.next;
        }
        assert_eq!(whole, source);
    }
}
