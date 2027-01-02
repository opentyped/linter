//! Architecture reports already contain human-readable findings and locations.
use super::text::Text;

pub(super) struct Report<'a> {
    pub(super) out: &'a mut Text,
    pub(super) details: bool,
}

impl Report<'_> {
    pub(super) fn show(&mut self, action: &str, report: &str, project: bool) {
        let report = report.trim_end();
        let body = match action {
            "check" => self.check(report),
            "overview" if !project => self.placement(report),
            "overview" if !self.details => Self::overview(report),
            "dependencies" if project => Self::dependencies(report),
            _ => report.to_owned(),
        };
        self.bounded(action, body);
    }

    fn bounded(&mut self, action: &str, body: String) {
        let limit = body.floor_char_boundary(39_500);
        if limit == body.len() {
            self.out.line(body);
            return;
        }
        let end = body[..limit].rfind('\n').unwrap_or(limit);
        self.out.line(&body[..end]);
        self.truncated(action);
    }

    fn placement(&mut self, report: &str) -> String {
        if report.lines().any(|line| line.starts_with("in ") && line.contains(" [")) {
            self.out.line("Layers show the level in brackets and the matched path after `as`.");
        }
        if !self.details
            && let Some((local, common)) = report.split_once("\neverywhere:\n")
            && !common.is_empty()
        {
            return format!(
                "{local}\n\nFor project-wide rules, repeat arch_overview with the same path and details=true."
            );
        }
        report.to_owned()
    }

    /// Keep the first two levels of the project tree.
    fn overview(report: &str) -> String {
        let Some((tree, gaps)) = report.split_once("\n\n") else { return report.to_owned() };
        let mut lines: Vec<_> = tree.lines().filter(|line| !line.starts_with("    ")).collect();
        if lines.len() < tree.lines().count() {
            lines.push("Use details=true for all layers or pass a file path for its rules.");
        }
        lines.push("");
        let mut body = lines.join("\n");
        Self::gaps(&mut body, gaps);
        body
    }

    fn gaps(body: &mut String, gaps: &str) {
        let mut sections = gaps.lines().peekable();
        while let Some(header) = sections.next() {
            body.push('\n');
            body.push_str(header);
            let mut rows = Vec::new();
            while let Some(line) = sections.next_if(|line| line.starts_with("  ")) {
                rows.push(line.trim());
            }
            if !rows.is_empty() {
                body.push(' ');
                body.push_str(&Self::sample(&rows));
            }
        }
    }

    fn sample(rows: &[&str]) -> String {
        match rows {
            [first, second, third, _, ..] => format!("{first}, {second}, {third}, …"),
            _ => rows.join(", "),
        }
    }

    /// Findings and dependency rows precede the detailed reference and policy tables.
    fn dependencies(report: &str) -> String {
        let Some((rows, detail)) = report.split_once("\n\nObserved caller -> dependency") else {
            return report.to_owned();
        };
        if detail.lines().count() <= 20 {
            return report.to_owned();
        }
        let checks = detail.lines().find(|line| line.starts_with("Configured checks: "));
        let hint =
            "Use arch_dependencies with a file or directory path for references and permissions.";
        [Some(rows), checks, Some(hint)].into_iter().flatten().collect::<Vec<_>>().join("\n")
    }

    /// The CLI puts totals last. Preserve them even when a long report is clipped.
    fn check(&mut self, report: &str) -> String {
        let (findings, skipped) =
            report.rsplit_once("\nnot asked, as they run programs: ").unwrap_or((report, ""));
        let (lines, totals) = findings.rsplit_once('\n').unwrap_or(("", findings));
        self.out.line(totals);
        self.out.field("Skipped external checks", skipped);
        if !totals.ends_with(", 0 excepted")
            && !lines.lines().any(|s| s == "Allowed by project exceptions")
        {
            self.out.line("Use exceptions=true to list the allowed findings.");
        }
        let mut hints = std::collections::BTreeSet::new();
        lines
            .lines()
            .filter(|line| !line.starts_with("    ") || hints.insert(*line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn truncated(&mut self, action: &str) {
        let filter = match action {
            "check" => "paths",
            "rules" => "names",
            _ => "path",
        };
        self.out.line(format!("Report truncated. Narrow the request with {filter}."));
    }
}
