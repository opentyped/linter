//! What a release offers a spec: its rules and languages, and what each says of itself.

use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use catalog::{Catalog, Entry};
use repo::{Lock, Repo};
use serde_json::{Value, json};
use spec::Spec;

/// Where an answer says how to have what it is about.
pub(crate) const TO_HAVE: &str = "to have it";

/// The one this program was released with.
pub(crate) fn catalog() -> Result<Catalog> {
    let text = include_str!(concat!(env!("OUT_DIR"), "/offered.json"));
    ensure!(
        !text.is_empty(),
        "this program was built by hand, and knows no release: \
         https://github.com/opentyped/linter/releases has those that do"
    );
    Catalog::parse(text)
}

/// Every rule and language, each on one line.
pub(crate) fn list(catalog: &Catalog) -> Value {
    let line = |entry: &Entry| {
        let what = serde_json::to_value(entry.subject).unwrap_or_default();
        json!({ "name": entry.name, "subject": what, "is": entry.summary() })
    };
    catalog.entries.iter().map(line).collect()
}

/// All that what is called `name` says of itself: as the spec of `repo` has it, or the release;
/// `arch.spec` is how a spec is written. One that does not read yet is when this is asked most:
/// then it is the release's, and why.
pub(crate) fn describe(repo: Option<&Repo>, name: &str) -> Result<Value> {
    if name == Spec::FILE {
        return Ok(json!({ "name": name, "about": spec::about() }));
    }
    let offered = catalog().ok().and_then(|catalog| catalog.find(name).cloned());
    let own = repo.map(|repo| repo.about(name)).transpose();
    let (own, unread) = match own {
        Ok(own) => (own.flatten(), None),
        Err(error) if offered.is_some() => (None, Some(format!("{error:#}"))),
        Err(error) => return Err(error),
    };
    let about = own.clone().or_else(|| offered.as_ref().map(|entry| entry.about.clone()));
    let about = about.with_context(|| format!("no rule or language is called `{name}`"))?;
    let mut answer = json!({ "name": name, "about": about });
    if let Some(unread) = unread {
        answer["not read"] = json!(unread);
    } else if own.is_some() {
        answer["in this spec"] = json!(true);
    } else {
        answer[TO_HAVE] = json!(format!("linter add {name}"));
    }
    if let Some(example) = offered.and_then(|entry| entry.example) {
        answer["example"] = json!({ "spec": example.spec, "finds": example.findings });
    }
    Ok(answer)
}

/// Has the spec of `repo` name each of `names`, and locks it; what each says of itself.
pub(crate) fn add(repo: &mut Repo, names: &[String]) -> Result<Value> {
    let catalog = catalog()?;
    let entry = |name: &String| {
        catalog.find(name).with_context(|| format!("no rule or language is called `{name}`"))
    };
    // All of them, or none.
    let entries = names.iter().map(entry).collect::<Result<Vec<_>>>()?;
    let added = repo.add(&entries)?;
    let answer = entries.into_iter().zip(added);
    let answer = answer
        .map(|(entry, added)| json!({ "name": entry.name, "added": added, "about": entry.about }));
    let answer = answer.collect();
    relock(repo)?;
    Ok(answer)
}

/// Writes a spec to begin with in `directory`, and locks it; its text.
pub(crate) fn init(directory: &Path, cache: &Path) -> Result<String> {
    let text = repo::start(directory, &catalog()?)?;
    relock(&Repo::open(directory, cache)?)?;
    Ok(text)
}

/// Locks `repo` to its spec as it is: what is of the release, to what that was released with.
pub(crate) fn relock(repo: &Repo) -> Result<()> {
    let mut known: Lock = repo.last()?;
    // One that was built by hand knows none: what its spec names answers for itself.
    for Entry { url, sha256, .. } in catalog().map(|all| all.entries).unwrap_or_default() {
        known.modules.entry(url).or_insert(sha256);
    }
    repo.lock(&repo.current(&known)?)
}
