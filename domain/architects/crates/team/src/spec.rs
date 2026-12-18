mod rule;

use std::sync::OnceLock;

use anyhow::Result;
use arch::{Accepted, Arch, Linter};
use download::Cache;
use host::Trust;

pub(crate) use rule::Rule;

use crate::repository::Path;

/// The arch.spec in force: the architects it names, the rules it checks with, and what `check` finds.
pub(crate) struct Spec {
    arch: Arch,
    /// The files of the architects it names, from its root.
    architects: Vec<Path>,
    /// The rules it checks with.
    checks: Vec<Rule>,
    /// Those of its rules that run programs.
    running: Vec<Rule>,
    /// How many problems `check` finds, or why it cannot tell, once that was asked.
    problems: OnceLock<Result<usize, String>>,
}

impl Spec {
    /// The one found from `directory`, there or above it; none where there is none.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub(crate) fn find(directory: &std::path::Path, cache: &Cache) -> Result<Option<Self>> {
        let Some(arch) = Arch::find(directory, cache)? else { return Ok(None) };
        let spec = arch.text().parse::<spec::Spec>()?.finished()?;
        let architects = spec.architects().iter().map(|it| Path::from(it.as_str()));
        let architects = architects.collect();
        let checks = spec.checks().iter().map(|it| Rule::from(it.rule().as_str())).collect();
        let running = spec.rules().iter().filter(|it| !it.permissions().is_empty());
        let running = running.map(|it| Rule::from(it.name().as_str())).collect();
        Ok(Some(Self { arch, architects, checks, running, problems: OnceLock::new() }))
    }

    /// The files of the architects it names, from its root, as it names them.
    pub(crate) fn architects(&self) -> &[Path] {
        &self.architects
    }

    /// The text of the file at `path`, from its root.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn read(&self, path: &Path) -> Result<String> {
        self.arch.root.text(&path.to_string())
    }

    /// The text of the skill `name` of the architect whose file is at `path`: it is in `skills`, beside the
    /// directory of that file.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn skill(&self, path: &Path, name: &str) -> Result<String> {
        self.read(&path.parent().parent().join("skills").join(&format!("{name}.md")))
    }

    /// Whether it checks with `rule`.
    pub(crate) fn checks(&self, rule: &Rule) -> bool {
        self.checks.contains(rule)
    }

    /// Those of its rules that run programs.
    pub(crate) fn running(&self) -> &[Rule] {
        &self.running
    }

    /// How many problems `check` finds without the rules that run programs, those accepted not counted, and one
    /// more when the spec is not written as `linter fmt` writes it; or why it cannot tell. It is asked once.
    pub(crate) fn problems(&self) -> Result<usize, String> {
        let found =
            || match Linter::locked(&self.arch).and_then(|linter| linter.check(Trust::Nothing)) {
                Ok(report) => Ok(report.findings.len()),
                Err(error) => Err(format!("{error:#}")),
            };
        self.problems.get_or_init(found).clone()
    }

    /// How many problems are accepted.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub(crate) fn accepted(&self) -> Result<usize> {
        Ok(self.arch.read::<Accepted>()?.map_or(0, |accepted| accepted.len()))
    }
}
