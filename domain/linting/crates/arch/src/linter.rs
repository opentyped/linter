use std::sync::Arc;

use anyhow::{Context as _, Result, bail, ensure};
use error::Kind;
use hash::Sha256;
use host::{Finding, ModuleMap, Report, Repository, Trust};
use lang::Definition;
use source::{Code, Entries, Entry, Installation, Languages, Revision, Selection};
use spec::{Lock, Name, Path, Rule, Scope, Spec, layer::File};
use wasm::{
    module::{Location, PinMap},
    runtime::{self, Engine},
};

use crate::{
    Arch, NoLock,
    arch::{definition, entries, module, pins},
    errors::classify,
    finished, invalid_spec, pinned,
};

/// Text reported by a project module and the identity of the rule that produced it.
#[derive(Debug)]
pub struct ModuleDescription {
    /// The module's own Markdown.
    pub about: String,
    /// Digest of the exact bytes that produced the rule description. Languages have none.
    pub rule: Option<Sha256>,
}

impl ModuleDescription {
    /// A named rule was found but its module could not describe itself.
    pub const UNAVAILABLE_RULE: &str = "unavailable_rule";

    /// Identify the loaded module in the same read as its description.
    ///
    /// # Errors
    /// Report failures loading or parsing the requested module.
    pub fn read(linter: &Linter<'_>, name: &str) -> Result<Option<Self>> {
        if let Some(rule) = linter.spec.rules().get(&Name::from(name)) {
            return Self::from_rule(linter, rule).map(Some).with_context(|| {
                let line = rule.line();
                Kind::FailedPrecondition
                    .message(format!(
                        "Cannot describe rule `{name}` at {line}. Check its module and lock."
                    ))
                    .with_reason(Self::UNAVAILABLE_RULE)
            });
        }
        let language = linter.language(|definition| definition.name == name)?;
        Ok(language.map(|definition| Self { about: definition.to_string(), rule: None }))
    }
    fn from_rule(linter: &Linter<'_>, rule: &Rule) -> Result<Self> {
        let wasm = module(linter.arch, &linter.pins, rule.address().as_str())?;
        let about = host::describe(&linter.runtime, &wasm)?;
        Ok(Self { about, rule: Some(Sha256::of(&wasm)) })
    }
}

/// How many installed directories are listed: a vendored dependency may be one each.
const LISTED: usize = 10;

/// Stopslop of one repository: its spec read strictly, with the modules it names as a lock pins them. It checks
/// the repository, says what a rule or language of the spec is, and how its languages see a file.
pub struct Linter<'a> {
    /// What is kept of the repository it lints.
    pub(crate) arch: &'a Arch,
    /// Its spec, read strictly.
    pub(crate) spec: Spec,
    /// What the modules the spec names at an address must be.
    pub(crate) pins: PinMap,
    /// What every module runs in.
    runtime: Engine,
}

impl<'a> Linter<'a> {
    /// That of `arch`, as it is locked.
    ///
    /// # Errors
    ///
    /// When it is not locked to its very text, the lock cannot be read, or the spec does not read.
    pub fn locked(arch: &'a Arch) -> Result<Self> {
        let lock = arch.locked()?.map_err(NoLock::failure)?;
        let spec = pinned(arch.text(), &lock)?;
        Ok(Self { arch, spec, pins: pins(lock.digests())?, runtime: runtime::start()? })
    }

    /// That of `arch`, with what it names as it was last locked, or as nothing is: describing and placing a file
    /// do not wait for a lock.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or the lock is there and cannot be read.
    pub fn last_locked(arch: &'a Arch) -> Result<Self> {
        let spec = finished(arch.text())?;
        let last = arch.read::<Lock>()?;
        Ok(Self {
            arch,
            spec,
            pins: pins(last.iter().flat_map(Lock::digests))?,
            runtime: runtime::start()?,
        })
    }

    /// What is read for a check: the repository's root, its spec, the graph of its code in the languages the spec
    /// names, and its untracked files.
    ///
    /// # Errors
    ///
    /// When a language does not read, or what was not written here is among its files.
    pub fn repository(&self) -> Result<Repository> {
        let (root, cache) = (&self.arch.root, &self.arch.cache);
        let Entries { all, untracked } = entries(&root.directory)?;
        let holds = |scopes: &[Scope], path: &str| {
            scopes.iter().any(|scope| scope.globs().holds(&Path::from(path)))
        };
        let ignore = |entry: &Entry| holds(self.spec.ignores(), &entry.to_string());
        let tests = |path: &str| holds(self.spec.tests(), path);
        // Reject nested repositories before downloading language modules.
        let inner = |entry: &&Entry| matches!(entry, Entry::Repository(_)) && !ignore(entry);
        if let Some(inner) = all.iter().find(inner) {
            bail!(Kind::FailedPrecondition.message(format!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in stopslop.spec with a reason"
            )));
        }
        let located = |found: Result<(&str, _)>| found.map(|(at, one)| (Location::from(at), one));
        let definitions = self.definitions().map(located).collect::<Result<_>>()?;
        let languages = Languages::load(definitions, root, cache, &self.runtime).map_err(|e| {
            classify(
                e,
                Kind::FailedPrecondition,
                "check the language definitions and modules named in stopslop.spec",
            )
        })?;
        // Language definitions identify installed dependencies.
        let seen: Vec<String> =
            all.iter().filter(|entry| !ignore(entry)).map(ToString::to_string).collect();
        refuse(&Installation::find(root, &seen, &languages))?;
        let selection = Selection::split(all, ignore);
        let graph = Code::read(root, &languages, selection, &tests, &self.runtime)?.into();
        let untracked = untracked.iter().map(ToString::to_string).collect();
        let root = root.directory.clone();
        let spec_revision = Revision::of(self.arch.text().as_bytes());
        Ok(Repository { root, spec: self.spec.clone(), spec_revision, graph, untracked })
    }

    /// Run the rules permitted by `trust` and report stale documents.
    ///
    /// # Errors
    ///
    /// When the repository cannot be read, or a rule's module cannot be had.
    pub fn lint(&self, trust: Trust) -> Result<Report> {
        with_documents(self.arch, self.rules(trust)?)
    }

    pub(crate) fn rules(&self, trust: Trust) -> Result<Report> {
        let repository = Arc::new(self.repository()?);
        let load = |rule: &Rule| module(self.arch, &self.pins, rule.address().as_str());
        let rules = ModuleMap::load(&self.runtime, repository.spec.rules(), load)?;
        host::lint(&repository, &rules, trust)
    }

    /// Read the graph and judge selected rules on that same snapshot, without running programs.
    ///
    /// # Errors
    /// When the repository, a module or a check cannot be read.
    pub fn inspect(&self, names: &[&str]) -> Result<(Arc<Repository>, Report)> {
        let (repository, inspection) = self.inspect_in(names, "")?;
        Ok((repository, inspection.report))
    }

    /// Keep incoming violations for a path as well as findings at the path itself.
    ///
    /// # Errors
    /// If graph loading, checking or reference validation fails.
    pub fn inspect_in(
        &self,
        names: &[&str],
        scope: &str,
    ) -> Result<(Arc<Repository>, host::Inspection)> {
        let repository = Arc::new(self.repository()?);
        let selected = |rule: &&Rule| names.contains(&rule.name().as_str());
        let rules: Vec<_> = self.spec.rules().iter().filter(selected).cloned().collect();
        let load = |rule: &Rule| module(self.arch, &self.pins, rule.address().as_str());
        let modules = ModuleMap::load(&self.runtime, &rules, load)?;
        let mut inspection =
            host::inspect_rules(&repository, &modules, Trust::Nothing, &rules, scope)?;
        inspection.report.findings.retain(|f| names.contains(&f.rule.as_str()));
        Ok((repository, inspection))
    }

    /// Report current findings, including whether the spec needs formatting.
    ///
    /// # Errors
    ///
    /// When a check fails to run or the spec cannot be formatted.
    pub fn check(&self, trust: Trust) -> Result<Report> {
        finish(self.arch, self.rules(trust)?)
    }

    /// Describe a declared rule or language. Rules take precedence on a name collision.
    ///
    /// # Errors
    ///
    /// Report failures loading or parsing the requested module.
    pub fn describe(&self, name: &str) -> Result<Option<String>> {
        Ok(ModuleDescription::read(self, name)?.map(|module| module.about))
    }

    /// The first matching language decides whether a file shares its stem directory's layer.
    ///
    /// # Errors
    ///
    /// Report an unreadable definition encountered before the match.
    pub fn file(&self, path: &str) -> Result<File> {
        let language = self.language(|definition| definition.reads(path))?;
        let path = Path::from(path);
        Ok(if language.is_some_and(|definition| definition.modules.has_file_modules()) {
            File::Stem(path)
        } else {
            File::Plain(path)
        })
    }

    /// Stop at the first match or error. Later URLs may require a download.
    fn language(&self, matches: impl Fn(&Definition) -> bool) -> Result<Option<Definition>> {
        for found in self.definitions() {
            let (_, language) = found?;
            if matches(&language) {
                return Ok(Some(language));
            }
        }
        Ok(None)
    }

    /// Each language its spec names, where it is and what its file defines, in their order; each read only when it
    /// is come to.
    fn definitions(&self) -> impl Iterator<Item = Result<(&str, Definition)>> {
        self.spec.languages().iter().map(|language| {
            let location = language.as_str();
            Ok((location, definition(module(self.arch, &self.pins, location)?, location)?))
        })
    }
}

/// Refuses a repository that has `found` among its files: reading it would take the time of all of it.
fn refuse(found: &[Installation]) -> Result<()> {
    let more = found.len().saturating_sub(LISTED);
    let more = if more > 0 { format!("\n  and {more} more") } else { String::new() };
    let tell = |one: &Installation| {
        let files = if one.count == 1 { "file" } else { "files" };
        format!("  {}: {} {files}", one.directory, one.count)
    };
    ensure!(
        found.is_empty(),
        Kind::FailedPrecondition.message(format!(
            "this is installed or built, not written here, so nothing was checked:\n{}{more}\n\
         have .gitignore leave it out, or where it is committed, stopslop.spec: \
         ignore \"<directory>/**\" reason=\"<why>\"",
            found.iter().take(LISTED).map(tell).collect::<Vec<_>>().join("\n")
        ))
    );
    Ok(())
}

fn with_documents(arch: &Arch, mut report: Report) -> Result<Report> {
    for doc in store::docs::stale(&arch.root.directory)? {
        if let Some(violation) = doc.template_violation {
            let message = format!("Document '{}' fails its template. {violation}", doc.id);
            let mut finding =
                Finding::new("docs", &format!(".stopslop/documents/{}.md", doc.id), None, message)
                    .hint("Read the template in Docs and correct the saved Markdown.");
            finding.document = Some(doc.id.clone());
            finding.firm = true;
            report.findings.push(finding);
        }
        for path in doc.changed {
            let message = format!(
                "Document '{}' needs review because a linked path changed or was removed.",
                doc.id
            );
            let mut finding = Finding::new("docs", &path, None, message)
                .hint("Review the changes and save the document in Docs.");
            finding.document = Some(doc.id.clone());
            finding.firm = true;
            report.findings.push(finding);
        }
    }
    Ok(report)
}

pub(crate) fn finish(arch: &Arch, report: Report) -> Result<Report> {
    let mut report = with_documents(arch, report)?;
    let text = arch.text();
    if spec::format(text).map_err(invalid_spec)? != text {
        let message = "is not written as `stopslop fmt` writes it".to_owned();
        let finding = Finding::new("spec", Spec::FILE, None, message).hint("stopslop fmt");
        report.findings.push(finding);
    }
    Ok(report)
}
