//! A `stopslop:allow` comment, which lets findings off: `stopslop:allow nesting -- why`.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Comment, File};
use position::{Line, Lines};
use spec::{Name, Rules};

use crate::finding::Finding;

/// What one starts with, after its comment's marks.
const ALLOW: &str = "stopslop:allow";
/// What follows that where it lets off in the whole file.
const FILE: &str = "-file";
/// What comes between its rules and why.
const WHY: &str = "--";

/// A source directive, the rules it names and the effect it had on each.
pub(crate) struct Allow<'a> {
    file: &'a File,
    comment: &'a Comment,
    /// The rules it names, by the names the spec gives them.
    rules: Vec<&'a str>,
    /// Why; empty when it does not say.
    why: &'a str,
    /// Where it lets them off.
    reach: Reach,
    reached: BTreeMap<&'a str, Effect>,
}

enum Effect {
    FirmOnly,
    Suppressed,
}

/// Where a `stopslop:allow` comment lets findings off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// In the whole file, and where a finding has no line.
    File,
    /// On these lines.
    Lines(Lines),
}

impl<'a> Allow<'a> {
    /// Read a directive on the first line of a regular comment.
    pub(crate) fn read(file: &'a File, comment: &'a Comment) -> Option<Self> {
        // The parser also captures documentation strings. Never skip quotes or Markdown.
        let first = comment.text.lines().next()?;
        let body = ["//", "/*", "#"].into_iter().find_map(|open| first.strip_prefix(open))?;
        let body = body.trim_start_matches([' ', '\t']);
        let text = body.strip_prefix(ALLOW).or_else(|| body.strip_prefix("linter:allow"))?;
        let (rules, why) = text.split_once(WHY).unwrap_or((text, ""));
        let whole = rules.strip_prefix(FILE);
        // Its word ends where its rules start: `stopslop:allowed` is none.
        let rules = whole.unwrap_or(rules);
        let separators = [',', ' ', '\t'];
        if !rules.is_empty() && !rules.starts_with(separators) {
            return None;
        }
        let reach = if whole.is_some() { Reach::File } else { Reach::Lines(comment.about) };
        let rules = rules.split(separators).filter(|rule| !rule.is_empty()).collect();
        Some(Self { file, comment, rules, why: why.trim(), reach, reached: BTreeMap::new() })
    }

    fn problem(&self, message: impl Into<String>) -> Finding {
        Finding::new("allow", &self.file.path, Some(self.comment.line), message)
            .hint("stopslop:allow <rule> -- <why>, or remove it")
    }

    /// Reject an invalid directive before it can hide a finding.
    pub(crate) fn fault(&self, rules: &Rules) -> Option<Finding> {
        if self.rules.is_empty() {
            Some(self.problem("names no rule"))
        } else if let Some(rule) =
            self.rules.iter().find(|name| !rules.contains(&Name::from(**name)))
        {
            Some(self.problem(format!("names `{rule}`, which is no rule of stopslop.spec")))
        } else {
            self.why.is_empty().then(|| self.problem("does not say why"))
        }
    }

    /// Record the match even when a firm finding must stay in the report.
    pub(crate) fn matches(&mut self, finding: &Finding) -> bool {
        let Some(rule) = self.matching_rule(finding) else { return false };
        if finding.firm {
            self.reached.entry(rule).or_insert(Effect::FirmOnly);
        } else {
            self.reached.insert(rule, Effect::Suppressed);
        }
        true
    }

    /// The rule named by this directive that applies at the finding's location.
    fn matching_rule(&self, finding: &Finding) -> Option<&'a str> {
        if finding.path != self.file.path || !self.reaches(finding.line) {
            return None;
        }
        self.rules.iter().copied().find(|&rule| rule == finding.rule)
    }

    /// Whether it holds on `line`; what is on no line is the file's.
    fn reaches(&self, line: Option<Line>) -> bool {
        match self.reach {
            Reach::File => true,
            Reach::Lines(lines) => line.is_some_and(|line| lines.holds(line)),
        }
    }

    /// Explain each checked rule that the directive could not suppress.
    pub(crate) fn idle(&self, checked: &BTreeSet<&str>) -> impl Iterator<Item = Finding> {
        self.rules.iter().filter_map(|&rule| match self.reached.get(rule) {
            Some(Effect::Suppressed) => None,
            Some(Effect::FirmOnly) => {
                let message = format!("cannot suppress firm findings from `{rule}`");
                Some(
                    self.problem(message)
                        .hint("remove this allowance and fix the reported violation"),
                )
            }
            None if !checked.contains(rule) => None,
            None => Some(self.problem(format!("lets `{rule}` off, which finds nothing here"))),
        })
    }
}

#[cfg(test)]
mod tests {
    use graph::{Comment, File};
    use position::{Line, Lines};

    use super::{Allow, Reach};

    #[test]
    fn examples_and_docstrings_never_suppress_findings() {
        let file = File::default();
        let directive = "stopslop:allow nesting -- special price tier";
        let recognized = |prefix: &str| {
            let comment = Comment {
                line: Line::from(1),
                text: format!("{prefix}{directive}"),
                about: Lines::one(Line::from(2)),
            };
            Allow::read(&file, &comment).is_some()
        };
        for prefix in ["// ", "# ", "/* ", "//", "#\t"] {
            assert!(recognized(prefix), "{prefix:?}");
        }
        for prefix in
            ["// `", "# - ", "// > ", "/*\n", "\"\"\"", "'''", "/// ", "//! ", "/* * ", ""]
        {
            assert!(!recognized(prefix), "{prefix:?}");
        }
    }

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
        assert_eq!(read("// linter:allow-file nesting -- legacy"), Some(Reach::File));
        assert_eq!(read("// stopslop:allow-file nesting, slim -- why"), Some(Reach::File));
        assert_eq!(
            read("// stopslop:allow nesting -- why"),
            Some(Reach::Lines(Lines::one(Line::from(1))))
        );
        assert!(read("// stopslop:allowed nesting").is_none());
        assert!(read("// stopslop:allow-filed nesting").is_none());
    }
}
