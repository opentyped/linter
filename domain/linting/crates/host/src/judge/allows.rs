use graph::Graph;
use spec::Rules;
use std::collections::BTreeSet;

use super::allow::Allow;
use crate::finding::Finding;

/// Valid source directives in file and line order.
pub(crate) struct Allows<'a>(Vec<Allow<'a>>);

impl<'a> Allows<'a> {
    pub(crate) fn read(graph: &'a Graph, rules: &Rules) -> (Self, Vec<Finding>) {
        let mut valid = Vec::new();
        let mut invalid = Vec::new();
        for file in &graph.files {
            for allow in file.comments.iter().filter_map(|comment| Allow::read(file, comment)) {
                match allow.fault(rules) {
                    Some(problem) => invalid.push(problem),
                    None => valid.push(allow),
                }
            }
        }
        (Self(valid), invalid)
    }

    /// Only the first matching comment suppresses an ordinary finding.
    /// Every matching comment must account for a firm finding.
    pub(crate) fn matches(&mut self, finding: &Finding) -> bool {
        let mut matched = false;
        for allow in &mut self.0 {
            if !allow.matches(finding) {
                continue;
            }
            matched = true;
            if !finding.firm {
                break;
            }
        }
        matched
    }

    pub(crate) fn idle(&self, checked: &BTreeSet<&str>) -> impl Iterator<Item = Finding> {
        self.0.iter().flat_map(|allow| allow.idle(checked))
    }
}

#[cfg(test)]
mod tests {
    use graph::{Comment, File, Graph};
    use position::{Line, Lines};
    use spec::Spec;

    use super::{Allows, Finding};

    const FIRM: &str = "cannot suppress firm findings from `whole`";

    fn declaration(line: u32) -> Comment {
        let line = Line::from(line);
        Comment {
            line,
            text: "// stopslop:allow whole -- generated extension".into(),
            about: Lines { first: line, last: Line::from(7) },
        }
    }

    fn diagnostics(first: Comment, firm: &[bool]) -> anyhow::Result<Vec<(u32, String)>> {
        let spec: Spec = "rule \"whole\" \"whole.wasm\"\nwhole\n".parse()?;
        let mut graph = Graph::default();
        graph.files.push(File {
            path: "brush.rs".into(),
            comments: vec![first, declaration(4)],
            ..File::default()
        });
        let (mut allows, invalid) = Allows::read(&graph, spec.rules());
        assert!(invalid.is_empty());
        for &is_firm in firm {
            let mut finding = Finding::new("whole", "brush.rs", Some(Line::from(5)), "split impl");
            finding.firm = is_firm;
            assert!(allows.matches(&finding));
        }
        Ok(allows
            .idle(&std::collections::BTreeSet::from(["whole"]))
            .map(|f| (f.line.map_or(0, u32::from), f.message))
            .collect())
    }

    #[test]
    fn file_and_declaration_both_report_a_firm_match() -> anyhow::Result<()> {
        let file = Comment {
            line: Line::from(1),
            text: "// stopslop:allow-file whole -- generated file".into(),
            about: Lines::one(Line::from(1)),
        };
        assert_eq!(diagnostics(file, &[true])?, [(1, FIRM.into()), (4, FIRM.into())]);
        Ok(())
    }

    #[test]
    fn adjacent_directives_both_report_a_firm_match() -> anyhow::Result<()> {
        assert_eq!(diagnostics(declaration(3), &[true])?, [(3, FIRM.into()), (4, FIRM.into())]);
        Ok(())
    }

    #[test]
    fn only_the_first_directive_suppresses_an_ordinary_finding() -> anyhow::Result<()> {
        let unused = "lets `whole` off, which finds nothing here";
        assert_eq!(diagnostics(declaration(3), &[false])?, [(4, unused.into())]);
        Ok(())
    }

    #[test]
    fn a_firm_match_remains_for_the_directive_that_suppressed_nothing() -> anyhow::Result<()> {
        for order in [[true, false], [false, true]] {
            assert_eq!(diagnostics(declaration(3), &order)?, [(4, FIRM.into())]);
        }
        Ok(())
    }
}
