//! The code of a repository, read as its spec says; and nothing, when what was not written here is among it.

use std::sync::Arc;

use anyhow::{Context as _, Result, bail, ensure};
use graph::Graph;
use host::Repository;
use source::{Code, Files, Installed, Languages, Modules, Paths};
use spec::{Path, Spec};

use crate::definitions::definitions;

/// How many installed directories are listed: a vendored dependency may be one each.
const LISTED: usize = 10;

/// What is read of the repository `modules` are had in for a check: its `spec`, and the graph of its code in the
/// languages that names, as `modules` has them.
pub(crate) fn read(spec: Spec, modules: &Modules) -> Result<Repository> {
    let Files { all, untracked } = Files::of(&modules.root)?;
    let graph = Arc::new(graph(&spec, modules, all)?);
    let (root, untracked) = (modules.root.clone(), untracked.into_iter().collect());
    Ok(Repository { root, spec, graph, untracked })
}

/// The graph of `all` the files of a repository, in the languages `spec` names, as `modules` has them.
fn graph(spec: &Spec, modules: &Modules, all: Vec<String>) -> Result<Graph> {
    let ignore =
        |path: &str| spec.ignores().iter().any(|one| one.patterns().holds(&Path::from(path)));
    let tests = |path: &str| spec.tests().iter().any(|one| one.patterns().holds(&Path::from(path)));
    if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
        bail!(
            "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
             leave it out, make it a submodule, or ignore it in arch.spec with a reason"
        );
    }
    let owned = |found: Result<(&str, _)>| found.map(|(location, one)| (location.to_owned(), one));
    let read = definitions(spec.languages(), modules).map(owned).collect::<Result<_>>()?;
    let languages = Languages::load(modules, read).context("arch.spec")?;
    let read: Vec<String> = all.iter().filter(|path| !ignore(path)).cloned().collect();
    refuse(&Installed::among(&modules.root, &read, &languages.all))?;
    let paths = Paths { all, ignore: &ignore, tests: &tests };
    Ok(Code::read(&modules.root, &languages, paths)?.into())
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
