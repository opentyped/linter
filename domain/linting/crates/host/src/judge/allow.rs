//! A `linter:allow` comment, which lets findings off: `linter:allow nesting -- why`.

use std::collections::BTreeSet;

use graph::{Comment, File};
use position::{Line, Lines};
use spec::{Name, Rules};

use super::fault::Fault;
use crate::finding::Finding;

/// What one starts with, after its comment's marks.
const ALLOW: &str = "linter:allow";
/// What follows that where it lets off in the whole file.
const FILE: &str = "-file";
/// What comes between its rules and why.
const WHY: &str = "--";

/// A `linter:allow` comment of a file, as it lets findings off: with the rules it names that
/// have let one off.
pub(crate) struct Allow<'a> {
    file: &'a File,
    comment: &'a Comment,
    /// The rules it names, by the names the spec gives them.
    rules: Vec<&'a str>,
    /// Why; empty when it does not say.
    why: &'a str,
    /// Where it lets them off.
    reach: Reach,
    reached: BTreeSet<&'a str>,
}

/// Where a `linter:allow` comment lets findings off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// In the whole file, and where a finding has no line.
    File,
    /// On these lines.
    Lines(Lines),
}

impl<'a> Allow<'a> {
    /// The `linter:allow` comment `comment` of `file` is, when it is one: after its marks, its
    /// first line starts `linter:allow` (about the lines the comment is about) or
    /// `linter:allow-file` (about the whole file), its word ending there, then names rules parted
    /// by commas or spaces, then `--` and why.
    pub(crate) fn read(file: &'a File, comment: &'a Comment) -> Option<Self> {
        let text = comment.text.trim_start_matches(|letter: char| !letter.is_alphanumeric());
        let text = text.lines().next()?.strip_prefix(ALLOW)?;
        let (rules, why) = text.split_once(WHY).unwrap_or((text, ""));
        let whole = rules.strip_prefix(FILE);
        // Its word ends where its rules start: `linter:allowed` is none.
        let rules = Some(whole.unwrap_or(rules));
        let rules = rules.filter(|rules| rules.is_empty() || rules.starts_with([',', ' ']))?;
        let reach = if whole.is_some() { Reach::File } else { Reach::Lines(comment.about) };
        let rules = rules.split([',', ' ']).filter(|rule| !rule.is_empty()).collect();
        Some(Self { file, comment, rules, why: why.trim(), reach, reached: BTreeSet::new() })
    }

    /// What is wrong with its form, where `rules` are the spec's: it names no rule, one of no
    /// `rules`, or no reason. Then it lets nothing off.
    pub(crate) fn fault(&self, rules: &Rules) -> Option<Fault<'a>> {
        let (file, comment) = (self.file, self.comment);
        let unknown = self.rules.iter().find(|name| !rules.contains(&Name::from(**name))).copied();
        if self.rules.is_empty() {
            Some(Fault::AllowWithoutRule(file, comment))
        } else if let Some(rule) = unknown {
            Some(Fault::AllowUnknownRule(file, comment, rule))
        } else if self.why.is_empty() {
            Some(Fault::AllowWithoutReason(file, comment))
        } else {
            None
        }
    }

    /// Lets `finding` off when it is in its file, of a rule it names, and on its lines.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        let here = finding.path == self.file.path && self.reaches(finding.line);
        let named = self.rules.iter().copied().find(|rule| *rule == finding.rule);
        let Some(rule) = named.filter(|_| here) else { return false };
        self.reached.insert(rule);
        true
    }

    /// Whether it holds on `line`; what is on no line is the file's.
    fn reaches(&self, line: Option<Line>) -> bool {
        match self.reach {
            Reach::File => true,
            Reach::Lines(lines) => line.is_some_and(|line| lines.holds(line)),
        }
    }

    /// That it lets off a rule which found nothing in its reach: the first such of its rules,
    /// but for those of `unasked`, which were not asked.
    pub(crate) fn idle(&self, unasked: &[String]) -> Option<Fault<'a>> {
        let idle =
            |rule: &&str| !self.reached.contains(rule) && !unasked.iter().any(|it| it == *rule);
        let rule = self.rules.iter().copied().find(idle)?;
        Some(Fault::AllowLetsOffNothing(self.file, self.comment, rule))
    }
}

#[cfg(test)]
mod tests {
    use graph::{Comment, File};
    use position::{Line, Lines};

    use super::{Allow, Reach};

    #[test]
    fn its_word_ends_where_its_rules_start() {
        let file = File::default();
        let read = |text: &str| {
            let comment = Comment {
                line: Line::from(1),
                text: text.to_owned(),
                about: Lines::one(Line::from(1)),
            };
            Allow::read(&file, &comment).map(|allow| allow.reach)
        };
        assert_eq!(read("// linter:allow-file nesting, slim -- why"), Some(Reach::File));
        assert_eq!(
            read("// linter:allow nesting -- why"),
            Some(Reach::Lines(Lines::one(Line::from(1))))
        );
        assert!(read("// linter:allowed nesting").is_none());
        assert!(read("// linter:allow-filed nesting").is_none());
    }
}
