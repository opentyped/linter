//! What a release offers a spec: its rules and languages, and what each says of itself.

use std::{collections::BTreeSet, path::Path};

use anyhow::{Context as _, Result};
use arch::{Arch, DigestMap};
use arch::{Catalog, Entry, Example};
use serde::Serialize;
use source::Cache;
use spec::Name;

/// Something a release has, on one line.
#[derive(Debug, Serialize)]
pub struct Offered {
    /// What it is called.
    pub name: String,
    /// What it is about: `language` for a language.
    pub subject: String,
    /// What it is for.
    pub is: String,
}

/// Each that is in `catalog`.
pub(crate) fn list(catalog: &Catalog) -> Vec<Offered> {
    let one = |entry: &Entry| Offered {
        name: entry.name.clone(),
        subject: entry.kind.to_string(),
        is: entry.summary(),
    };
    catalog.entries.iter().map(one).collect()
}

/// What a rule or language says of itself, or `arch.spec` of how it is written.
#[derive(Debug, Serialize)]
pub struct Described {
    /// What it is called.
    pub name: String,
    /// What it says, in Markdown.
    pub about: String,
    /// What it finds in a small repository.
    pub example: Option<Example>,
    /// What else there is to know.
    pub note: Option<String>,
}

/// All that what is called `name` says of itself: as the spec of `arch` has it, or the release.
/// A spec that does not read yet is when this is asked most: then it is the release's, and why.
pub(crate) fn describe(arch: Option<&Arch>, name: &str) -> Result<Described> {
    let name = name.to_owned();
    if name == "arch.spec" {
        let about = spec::Glossary::default().text().to_owned();
        return Ok(Described { name, about, example: None, note: None });
    }
    let catalog = Catalog::own()?;
    let entry = catalog.as_ref().and_then(|catalog| catalog.get(&name));
    let own = arch.map(|arch| arch::describe(arch, &name)).transpose();
    let (own, note) = match (own.map(Option::flatten), &entry) {
        (Ok(None), Some(entry)) => (None, Some(format!("to have it: linter add {}", entry.name))),
        (Ok(own), _) => (own, None),
        (Err(error), Some(_)) => (
            None,
            Some(format!(
                "this is the release's: what the spec names could not be read: {error:#}"
            )),
        ),
        (Err(error), None) => return Err(error),
    };
    if let Some(entry) = entry {
        let about = own.unwrap_or_else(|| entry.about());
        return Ok(Described { name, about, example: entry.example().cloned(), note });
    }
    // Neither a rule nor a language: one of the words a spec is written with, or nothing.
    let about = own.or_else(|| spec::Glossary::default().about(&name)).with_context(|| {
        format!("no rule or language, and no word of arch.spec, is called `{name}`")
    })?;
    Ok(Described { name, about, example: None, note })
}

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
    let locked = arch.kept.locked().is_ok();
    let new = arch::add(arch, &entries)?;
    if locked {
        relock(arch, false)?;
    }
    let added = names.iter().zip(new).filter(|(_, new)| *new);
    let added: Vec<String> = added.map(|(name, _)| name.clone()).collect();
    let spec: spec::Draft = arch.kept.text().parse()?;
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
    let moved = arch::settle(directory)?;
    let mut arch = Arch::open(directory, cache)?;
    arch.kept.locked()?;
    let Catalog { version, entries } = Catalog::released()?;
    let spec = arch.kept.spec()?;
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
    relock(&arch, false)?;
    let mut says = vec![format!("{} of {version} now, and locked", pairs.len())];
    says.extend(moved.then(|| "it is in arch/ now, with what is beside it".to_owned()));
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Writes a spec to begin with in `directory`, and locks it; its text.
pub(crate) fn init(directory: &Path, cache: &Cache) -> Result<String> {
    let arch = arch::start(directory, &Catalog::released()?, cache)?;
    // What cannot be had stops it before there is a spec that names it.
    relock(&arch, false)?;
    arch.kept.keep().map(str::to_owned)
}

/// Writes the spec of `arch` in the one form it has, and locks it again: what it says is as it was.
pub(crate) fn format(arch: &mut Arch) -> Result<String> {
    if !arch.kept.rewrite(spec::format(arch.kept.text())?)? {
        return Ok("it is written so already".to_owned());
    }
    relock(arch, false)?;
    Ok("written in its form, and locked".to_owned())
}

/// Locks `arch` to its spec as it is: what is of the release, to what that was released with; what
/// was locked already stays so, unless all is asked for `anew`.
pub(crate) fn relock(arch: &Arch, anew: bool) -> Result<()> {
    let mut known = if anew { DigestMap::default() } else { arch.kept.last()? };
    // One that was built by hand knows none: what its spec names answers for itself.
    let offered = Catalog::own()?.filter(|_| !anew);
    for (url, sha256) in &offered.map(|catalog| catalog.digests()).unwrap_or_default() {
        known.keep(url, sha256.clone());
    }
    arch.kept.save(&arch.current(&known)?)
}
