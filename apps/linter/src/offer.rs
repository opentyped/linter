//! What a release offers a spec: its rules and languages, and what each says of itself.

use std::{collections::BTreeSet, path::Path};

use anyhow::{Context as _, Result};
use arch::{Arch, Lock};
use catalog::{Catalog, Entry, Example};
use serde::Serialize;
use serde_json::{Value, json};
use source::Cache;

/// The catalog this program was released with; one that was built by hand has none.
pub(crate) fn offered() -> Result<Option<Catalog>> {
    let text = include_str!(concat!(env!("OUT_DIR"), "/offered.json"));
    if text.is_empty() { Ok(None) } else { Catalog::parse(text).map(Some) }
}

/// The same, where there has to be one.
pub(crate) fn catalog() -> Result<Catalog> {
    offered()?.context(
        "this program was built by hand, and knows no release: \
         https://github.com/opentyped/linter/releases has those that do",
    )
}

/// Every rule and language, each on one line.
pub(crate) fn list(catalog: &Catalog) -> Value {
    let line = |entry: &Entry| {
        let what = serde_json::to_value(entry.subject).unwrap_or_default();
        json!({ "name": entry.name, "subject": what, "is": entry.summary() })
    };
    catalog.entries.iter().map(line).collect()
}

/// What a rule or language says of itself, or `arch.spec` of how it is written.
#[derive(Serialize)]
pub(crate) struct Described {
    pub(crate) name: String,
    pub(crate) about: String,
    /// What it finds in a small repository.
    pub(crate) example: Option<Example>,
    /// What else there is to know.
    pub(crate) note: Option<String>,
}

/// All that what is called `name` says of itself: as the spec of `arch` has it, or the release.
/// A spec that does not read yet is when this is asked most: then it is the release's, and why.
pub(crate) fn describe(arch: Option<&Arch>, name: &str) -> Result<Described> {
    let name = name.to_owned();
    if name == "arch.spec" {
        return Ok(Described { name, about: spec::about(), example: None, note: None });
    }
    let entry = offered()?.and_then(|catalog| catalog.find(&name).cloned());
    let own = arch.map(|arch| arch.equipment(&arch.kept.last()?)?.about(&name)).transpose();
    let (own, note) = match (own.map(Option::flatten), &entry) {
        (Ok(None), Some(entry)) => {
            let how = match entry.named() {
                Some(_) => "to have it: linter add",
                None => "it is there already, and is told: linter architect",
            };
            (None, Some(format!("{how} {name}")))
        }
        (Ok(own), _) => (own, None),
        (Err(error), Some(_)) => (
            None,
            Some(format!(
                "this is the release's: what the spec names could not be read: {error:#}"
            )),
        ),
        (Err(error), None) => return Err(error),
    };
    let (about, example) = match entry {
        Some(entry) => (own.unwrap_or(entry.about), entry.example),
        None => (own.with_context(|| format!("no rule or language is called `{name}`"))?, None),
    };
    Ok(Described { name, about, example, note })
}

/// What became of a spec.
#[derive(Serialize)]
pub(crate) struct Taken {
    /// What it names now and did not before.
    pub(crate) added: Vec<String>,
    /// Whether it is locked. One that was changed before this is not: that is for who changed it.
    pub(crate) locked: bool,
    /// The rules it uses, and still does not name.
    pub(crate) lacking: BTreeSet<String>,
    /// Those it names now, and has no line of: they look at nothing yet.
    pub(crate) idle: Vec<String>,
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
    let catalog = catalog()?;
    let entry = |name: &String| {
        catalog.find(name).with_context(|| format!("no rule or language is called `{name}`"))
    };
    let entries = names.iter().map(entry).collect::<Result<Vec<_>>>()?;
    let locked = arch.kept.locked().is_ok();
    let new = arch.draft()?.add(&entries)?;
    if locked {
        relock(arch, false)?;
    }
    let added = names.iter().zip(new).filter(|(_, new)| *new);
    let added: Vec<String> = added.map(|(name, _)| name.clone()).collect();
    let (lacking, idle) = (arch.draft()?.lacking()?, arch.draft()?.idle()?);
    let idle = added.iter().filter(|name| idle.contains(*name)).cloned().collect();
    Ok(Taken { added, locked, lacking, idle })
}

/// Has the spec of `arch` name what it has of another release as it is in this one, and locks it.
/// Says what it did.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::settle(directory)?;
    let mut arch = Arch::open(directory, cache)?;
    arch.kept.locked()?;
    let Catalog { version, entries } = catalog()?;
    let spec = arch.kept.spec()?;
    let (mut pairs, mut gone) = (BTreeSet::new(), BTreeSet::new());
    for url in spec.modules() {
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
    arch.draft()?.replace(&pairs.iter().cloned().collect::<Vec<_>>())?;
    relock(&arch, false)?;
    let mut says = vec![format!("{} of {version} now, and locked", pairs.len())];
    says.extend(moved.then(|| "it is in arch/ now, with what is beside it".to_owned()));
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Writes a spec to begin with in `directory`, and locks it; its text.
pub(crate) fn init(directory: &Path, cache: &Cache) -> Result<String> {
    let text = arch::start(directory, &catalog()?)?;
    relock(&Arch::open(directory, cache)?, false)?;
    Ok(text)
}

/// Locks `arch` to its spec as it is: what is of the release, to what that was released with; what
/// was locked already stays so, unless all is asked for `anew`.
pub(crate) fn relock(arch: &Arch, anew: bool) -> Result<()> {
    let mut known = if anew { Lock::default() } else { arch.kept.last()? };
    // One that was built by hand knows none: what its spec names answers for itself.
    let offered = offered()?.filter(|_| !anew).into_iter().flat_map(|all| all.entries);
    for Entry { url, sha256, .. } in offered {
        if let Some(sha256) = sha256 {
            known.modules.entry(url).or_insert(sha256);
        }
    }
    arch.kept.lock(&arch.current(&known)?)
}
