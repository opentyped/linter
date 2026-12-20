use std::{fmt, sync::OnceLock};

use anyhow::Result;
use arch::{Accepted, Arch, Linter};
use download::Cache;
use host::Trust;
use itertools::Itertools as _;
use relative_path::{RelativePath, RelativePathBuf};
use spec::Name;

/// The arch.spec in force: the architects it names, the rules it checks with, and what `check` finds.
pub(crate) struct Spec {
    arch: Arch,
    /// The files of the architects it names, from its root.
    architects: Vec<RelativePathBuf>,
    /// The rules it checks with.
    checks: Vec<Name>,
    /// Those of its rules that run programs.
    running: Vec<Name>,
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
        let architects = spec.architects().iter().map(|it| RelativePathBuf::from(it.as_str()));
        let architects = architects.collect();
        let checks = spec.checks().iter().map(|it| it.rule().clone()).collect();
        let running = spec.rules().iter().filter(|it| !it.permissions().is_empty());
        let running = running.map(|it| it.name().clone()).collect();
        Ok(Some(Self { arch, architects, checks, running, problems: OnceLock::new() }))
    }

    /// The files of the architects it names, from its root, as it names them.
    pub(crate) fn architects(&self) -> &[RelativePathBuf] {
        &self.architects
    }

    /// The text of the file at `path`, from its root.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn read(&self, path: &RelativePath) -> Result<String> {
        self.arch.root.text(path.as_str())
    }

    /// The text of the skill `name` of the architect whose file is at `path`: it is in `skills`, beside the
    /// directory of that file.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn skill(&self, path: &RelativePath, name: &str) -> Result<String> {
        // Above the root is the root.
        let above =
            path.parent().and_then(RelativePath::parent).unwrap_or_else(|| RelativePath::new(""));
        self.read(&above.join("skills").join(format!("{name}.md")))
    }

    /// Whether it checks with `rule`.
    pub(crate) fn checks(&self, rule: &Name) -> bool {
        self.checks.contains(rule)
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

/// What it leaves to `linter check`: the rules that run programs, which the architects do not ask about; nothing
/// when there are none.
impl fmt::Display for Spec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.running.is_empty() {
            return Ok(());
        }
        let running = self.running.iter().join(", ");
        write!(f, "not asked, as they run programs: {running}; `linter check` does")
    }
}
