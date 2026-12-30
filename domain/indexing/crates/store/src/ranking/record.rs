const PASSAGE: usize = 260;

/// One text with resource-specific metadata. Only the text enters the index.
pub struct Record<T> {
    /// An exact ID match wins.
    pub id: String,
    /// Title or source location.
    pub title: String,
    /// Searchable text, including Markdown.
    pub body: String,
    /// Current details, such as a file's review status.
    pub metadata: T,
}

pub(crate) const CATALOG: &str = "catalog";
pub(crate) const DOCUMENT: &str = "document";
pub(crate) const ANNOTATION: &str = "annotation";

impl<T> Record<T> {
    pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Record<U> {
        Record { id: self.id, title: self.title, body: self.body, metadata: f(self.metadata) }
    }

    /// A heading followed by bounded passages in source order. The ordinal is the section ID.
    pub(crate) fn passages(&self) -> Vec<String> {
        let mut passages = vec![text::flat(&format!("{} {}", self.id, self.title))];
        for paragraph in self.body.split("\n\n") {
            if paragraph.starts_with("# ")
                && paragraph.trim_start_matches('#').trim() == self.title.trim()
            {
                continue;
            }
            let text = text::flat(paragraph);
            let mut rest = text.as_str();
            while !rest.is_empty() {
                let (part, tail) = split_passage(rest);
                passages.push(part.to_owned());
                rest = tail.trim_start();
            }
        }
        passages
    }
}

pub(super) fn split_passage(text: &str) -> (&str, &str) {
    let Some((end, _)) = text.char_indices().nth(PASSAGE) else { return (text, "") };
    let boundary = text[..end].rfind(' ').filter(|at| *at > 0).unwrap_or(end);
    text.split_at(boundary)
}
