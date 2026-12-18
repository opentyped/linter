//! What a release offers a spec: its rules and languages, and what each says of itself.

use std::{collections::BTreeSet, path::Path};

use anyhow::{Context as _, Result};
use arch::Arch;
use arch::Catalog;
use serde::Serialize;
use source::Cache;
use spec::Name;

use crate::lock;

/// What became of a spec.
#[derive(Debug, Serialize)]
pub struct Taken {
    /// What it names now and did not before.
    pub added: Vec<String>,
    /// Whether it is locked. One that was changed before this is not: that is for who changed it.
    pub locked: bool,
    /// The rules it uses, and still does not name.
    pub lacking: BTreeSet<String>,
    /// Those it names now, and has no line of: they look at nothing yet.
    pub idle: Vec<String>,
}

impl Taken {
    /// It in words, and what is to be done next.
    pub(crate) fn says(&self) -> String {
        let mut says: Vec<String> =
            self.added.iter().map(|name| format!("arch.spec names `{name}` now")).collect();
        if self.added.is_empty() {
            says.push("arch.spec names that already".to_owned());
        }
        if !self.idle.is_empty() {
            let idle = self.idle.join(" ");
            says.push(format!("no line uses it yet, and how one does: linter describe {idle}"));
        }
        let lacking: Vec<&str> = self.lacking.iter().map(String::as_str).collect();
        if !lacking.is_empty() {
            says.push(format!("it uses others it does not name: linter add {}", lacking.join(" ")));
        } else if !self.locked {
            says.push("it is not locked, as it was changed before: linter lock".to_owned());
        }
        says.join("\n")
    }
}

/// Has the spec of `arch` name each of `names`: all of them, or none.
pub(crate) fn add(arch: &mut Arch, names: &[String]) -> Result<Taken> {
    let catalog = Catalog::released()?;
    let entry = |name: &String| {
        catalog.get(name).with_context(|| format!("no rule or language is called `{name}`"))
    };
    let entries = names.iter().map(entry).collect::<Result<Vec<_>>>()?;
    let locked = arch.locked().is_ok();
    let new = arch::add(arch, &entries)?;
    if locked {
        lock::relock(arch)?;
    }
    let added = names.iter().zip(new).filter(|(_, new)| *new);
    let added: Vec<String> = added.map(|(name, _)| name.clone()).collect();
    let spec: spec::Draft = arch.text().parse()?;
    let lacking = spec.undeclared().map(|check| check.rule().to_string()).collect();
    // A rule no line uses looks at nothing yet.
    let idle = |name: &&String| {
        let name = Name::from(name.as_str());
        spec.rules().get(&name).is_some()
            && !spec.checks().iter().any(|check| *check.rule() == name)
    };
    let idle = added.iter().filter(idle).cloned().collect();
    Ok(Taken { added, locked, lacking, idle })
}

/// Has the spec of `arch` name what it has of another release as it is in this one, and locks it.
/// Says what it did.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::upgrade(directory)?;
    let mut arch = Arch::open(directory, cache)?;
    arch.locked()?;
    let Catalog { version, entries } = Catalog::released()?;
    let spec = arch.spec()?;
    let (mut pairs, mut gone) = (BTreeSet::new(), BTreeSet::new());
    for url in spec.modules().map(spec::Module::location) {
        // `<releases>/<version>/<file>`.
        let Some((of, file)) = url.rsplit_once('/') else { continue };
        let Some((releases, other)) = of.rsplit_once('/') else { continue };
        let here = format!("{releases}/{version}/");
        if other == version || !entries.iter().any(|entry| entry.url.starts_with(&here)) {
            continue;
        }
        let to = here + file;
        if entries.iter().any(|entry| entry.url == to) {
            pairs.insert((url.to_owned(), to));
        } else {
            gone.insert(format!("{version} has no {file}: {url} stays"));
        }
    }
    arch::readdress(&mut arch, &pairs.iter().cloned().collect::<Vec<_>>())?;
    lock::relock(&arch)?;
    let mut says = vec![format!("{} of {version} now, and locked", pairs.len())];
    says.extend(moved.then(|| "it is in arch/ now, with what is beside it".to_owned()));
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Writes a spec to begin with in `directory`, and locks it; its text.
pub(crate) fn init(directory: &Path, cache: &Cache) -> Result<String> {
    let arch = arch::init(directory, &Catalog::released()?, cache)?;
    Ok(arch.text().to_owned())
}

/// Writes the spec of `arch` in the one form it has, and locks it again: what it says is as it was.
pub(crate) fn format(arch: &mut Arch) -> Result<String> {
    if !arch.rewrite(spec::format(arch.text())?)? {
        return Ok("it is written so already".to_owned());
    }
    lock::relock(arch)?;
    Ok("written in its form, and locked".to_owned())
}
