use std::sync::Arc;

use anyhow::{Context as _, Result, bail, ensure};
use graph::Graph;
use host::{Finding, ModuleMap, Report, Repository, Trust};
use source::{Code, Files, Installed, Languages, Modules, Paths, engine};
use spec::{Path, Rule, Scope, Spec};

use crate::{Accepted, Arch, definitions::definitions};

/// How many installed directories are listed: a vendored dependency may be one each.
const LISTED: usize = 10;

/// The spec of a repository, read, with the modules it names as a lock pins them: what checking it takes.
pub struct Setup<'a> {
    /// Whose it is.
    arch: &'a Arch,
    /// Its spec, read strictly.
    spec: Spec,
    /// Where what the spec names is had from.
    modules: Modules,
}

impl<'a> Setup<'a> {
    /// That of `arch`, as it is locked.
    ///
    /// # Errors
    ///
    /// When it is not locked to its very text, the lock cannot be read, or the spec does not read.
    pub fn locked(arch: &'a Arch) -> Result<Self> {
        let lock = arch.locked()??;
        let spec = arch.text().parse()?;
        Ok(Self { arch, spec, modules: arch.modules(lock.digests()) })
    }

    /// What is read for a check: the repository's root, its spec, the graph of its code in the languages the spec
    /// names, and its untracked files.
    ///
    /// # Errors
    ///
    /// When a language does not read, or what was not written here is among its files.
    pub fn repository(&self) -> Result<Repository> {
        let Files { all, untracked } = Files::of(&self.modules.root)?;
        let graph = self.graph(all)?;
        let (root, untracked) = (self.modules.root.clone(), untracked.into_iter().collect());
        Ok(Repository { root, spec: self.spec.clone(), graph, untracked })
    }

    /// What every check finds, as far as `trust` lets. Nothing is known yet: see [`Self::check`].
    ///
    /// # Errors
    ///
    /// When the repository cannot be read, or a rule's module cannot be had.
    pub fn lint(&self, trust: Trust) -> Result<Report> {
        let repository = Arc::new(self.repository()?);
        let module = |rule: &Rule| self.modules.module(rule.source().as_str());
        let rules = ModuleMap::load(&engine()?, repository.spec.rules(), module)?;
        host::lint(&repository, &rules, trust)
    }

    /// What every check finds, settled with what was accepted, and the spec itself held to its one form: what
    /// `linter check` tells.
    ///
    /// # Errors
    ///
    /// When a check does not work, or `arch.accepted` does not read.
    pub fn check(&self, trust: Trust) -> Result<Report> {
        let mut report = self.lint(trust)?;
        if let Some(accepted) = self.arch.read::<Accepted>()? {
            accepted.settle(&mut report);
        }
        let text = self.arch.text();
        if spec::format(text)? != text {
            let message = "is not written as `linter fmt` writes it".to_owned();
            let finding = Finding::new("spec", Spec::FILE, None, message).hint("linter fmt");
            report.findings.push(finding);
        }
        Ok(report)
    }

    /// The graph of `all` the files of the repository, in the languages its spec names.
    fn graph(&self, all: Vec<String>) -> Result<Graph> {
        let holds = |scopes: &[Scope], path: &str| {
            scopes.iter().any(|scope| scope.globs().holds(&Path::from(path)))
        };
        let ignore = |path: &str| holds(self.spec.ignores(), path);
        let tests = |path: &str| holds(self.spec.tests(), path);
        // A repository inside stops it before the languages are read: none of its files would be.
        if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
            bail!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in arch.spec with a reason"
            );
        }
        let owned =
            |found: Result<(&str, _)>| found.map(|(location, one)| (location.to_owned(), one));
        let definitions = definitions(self.spec.languages(), &self.modules).map(owned);
        let languages = Languages::load(&self.modules, definitions.collect::<Result<_>>()?)
            .context("arch.spec")?;
        // Installed code stops it once the languages are read: they say what marks it.
        let seen: Vec<String> = all.iter().filter(|path| !ignore(path)).cloned().collect();
        refuse(&Installed::among(&self.modules.root, &seen, &languages.all))?;
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        Ok(Code::read(&self.modules.root, &languages, paths)?.into())
    }
}

/// Refuses a repository that has `found` among its files: reading it would take the time of all of it.
fn refuse(found: &[Installed]) -> Result<()> {
    let more = found.len().saturating_sub(LISTED);
    let more = if more > 0 { format!("\n  and {more} more") } else { String::new() };
    let tell = |one: &Installed| format!("  {}: {} files", one.directory, one.count);
    ensure!(
        found.is_empty(),
        "this is installed or built, not written here, so nothing was checked:\n{}{more}\n\
         have .gitignore leave it out, or where it is committed, arch.spec: \
         ignore \"<directory>/**\" reason=\"<why>\"",
        found.iter().take(LISTED).map(tell).collect::<Vec<_>>().join("\n")
    );
    Ok(())
}
