//! Comments that let a rule off: `linter:allow nesting -- why`.

use tree_sitter::Node as Piece;

use crate::{
    Allow, Shape,
    language::Role,
    outline::{Match, row},
    reader::Reader,
};

const ALLOW: &str = "linter:allow";
const WHOLE: &str = "-file";
const WHY: &str = "--";

impl Reader<'_> {
    /// What the file's comments allow. A comment beside code is about its line, one on a line
    /// of its own about the declaration or statement after it.
    pub(crate) fn allows(&self, matches: &[Match]) -> Vec<Allow> {
        let comments = matches.iter().filter_map(|one| one.get(Role::Shapes(Shape::Comment)));
        comments.filter_map(|comment| self.allow(comment, matches)).collect()
    }

    fn allow(&self, comment: Piece, matches: &[Match]) -> Option<Allow> {
        let text = self.text(comment).trim_start_matches(|letter: char| !letter.is_alphanumeric());
        let closing = self.language.definition.query.closing.as_deref().unwrap_or_default();
        let text = text.lines().next()?;
        let text = text.strip_suffix(closing).unwrap_or(text).strip_prefix(ALLOW)?;
        let (rules, reason) = text.split_once(WHY).unwrap_or((text, ""));
        let (rules, whole) = rules.strip_prefix(WHOLE).map_or((rules, false), |rest| (rest, true));
        let rules = rules.split([',', ' ']).filter(|rule| !rule.is_empty()).map(str::to_owned);
        let line = row(comment);
        Some(Allow {
            line,
            rules: rules.collect(),
            reason: reason.trim().to_owned(),
            lines: (!whole).then(|| self.about(comment, matches).unwrap_or((line, line))),
        })
    }

    /// The lines of what `comment` stands before, when it is on a line of its own.
    fn about(&self, comment: Piece, matches: &[Match]) -> Option<(u32, u32)> {
        let before = &self.source[..comment.start_byte()];
        let beside = before.rsplit('\n').next().is_some_and(|line| !line.trim().is_empty());
        if beside {
            return None;
        }
        let attributes = matches.iter().filter_map(|one| one.get(Role::Attribute));
        let attributes: Vec<_> = attributes.map(|attribute| attribute.byte_range()).collect();
        let is_attribute = |piece: &Piece| {
            let bytes = piece.byte_range();
            let within =
                |it: &std::ops::Range<usize>| bytes.start <= it.start && it.end <= bytes.end;
            // What is declared has its attributes inside it in some languages.
            attributes.iter().any(within) && self.around(*piece) == self.around(comment)
        };
        let mut next =
            std::iter::successors(comment.next_named_sibling(), Piece::next_named_sibling);
        let next = next.find(|next| !next.is_extra() && !is_attribute(next))?;
        Some((row(comment), next.end_position().row as u32 + 1))
    }
}
