//! What differs between the files there are and what arch.spec says of them: what is left to
//! describe. What Git or the spec ignores is no part of it.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

use anyhow::Result;
use arch::{Accepted, Arch, Lock};
use graph::{Graph, Target};
use host::located;
use spec::{Layer, Located, Spec, empty, place};

/// A file, and where the spec has no place for it: in the layer of that name, or in none when that
/// is empty. Nothing when it has one.
type Placed<'a> = (&'a str, Option<String>);

/// All that the spec of `arch` does not say of its files, and what it says of none.
pub(crate) fn answer(arch: &Arch, max: usize) -> Result<String> {
    let repository = arch.repository(&arch.kept.locked()?)?;
    let (spec, files) = (&repository.spec, &repository.graph.files);
    // What the spec itself is kept in is nothing to describe.
    let own = [Spec::FILE, Lock::FILE, Accepted::FILE];
    let listed = || files.iter().filter(|file| !own.contains(&&*file.path));
    let placed: Vec<Placed> =
        listed().map(|file| (file.path.as_str(), lost(&spec.layers, located(file)))).collect();
    let mut parts = Vec::new();
    for (layer, found) in whole(&placed) {
        let title = if layer.is_empty() {
            "in no layer".to_owned()
        } else {
            format!("in `{layer}`, and in no layer inside it")
        };
        parts.push((title, found.iter().map(|(at, files)| counted(at, files)).collect()));
    }
    let (mut unsaid, mut free) = (Vec::new(), Vec::new());
    each(&spec.layers, &mut Vec::new(), false, &mut |names, layer, leveled| {
        let name = format!("{} (arch.spec:{})", names.join("/"), layer.line);
        if layer.description.is_none() || !leveled {
            unsaid.push(name.clone());
        }
        if !is_held(spec, names) {
            free.push(name);
        }
    });
    parts.push(("layers that do not `describe` what they are, or how general".to_owned(), unsaid));
    parts.push(("layers with no rule of their own".to_owned(), free));
    let all: Vec<Located> = files.iter().map(located).collect();
    let idle = empty(&spec.layers, &all).into_iter();
    let idle =
        idle.map(|(layer, path)| format!("{} {path} (arch.spec:{})", layer.name, layer.line));
    parts.push(("layers where no file is".to_owned(), idle.collect()));
    let unread: Vec<&str> =
        listed().filter(|file| file.language.is_none()).map(|file| file.path.as_str()).collect();
    if !unread.is_empty() {
        parts.push(("in no language of arch.spec".to_owned(), vec![endings(&unread)]));
    }
    let lost = lost_imports(&repository.graph);
    let title = "imported, and by that name neither here nor in a manifest";
    parts.push((title.to_owned(), lost));
    let title = "of a package here, and which file of it is not known: only its package is";
    parts.push((title.to_owned(), unsure_imports(&repository.graph)));
    parts.retain(|(_, lines): &(String, Vec<String>)| !lines.is_empty());
    let said = parts.iter().map(|(title, lines)| section(title, lines, max));
    let said = said.collect::<String>();
    Ok(if said.is_empty() { "nothing: arch.spec has a place for all\n".to_owned() } else { said })
}

/// The layer `file` is in that has others inside, and not one for it; no name when it is in none.
fn lost(layers: &[Layer], file: Located) -> Option<String> {
    let (mut inside, mut names) = (layers, Vec::new());
    for place in place(layers, file) {
        inside = inside.iter().find(|layer| layer.name == place.layer).map_or(&[], |it| &it.layers);
        names.push(place.layer);
    }
    (names.is_empty() || !inside.is_empty()).then(|| names.join("/"))
}

/// Those of `files` that have no place, by the layer that has none for them: a directory instead
/// of what is in it, where that is so of all of it.
fn whole<'a>(files: &[Placed<'a>]) -> BTreeMap<String, BTreeMap<String, Vec<&'a str>>> {
    let above = |path: &'a str| path.match_indices('/').map(move |(at, _)| &path[..=at]);
    let mut kinds: BTreeMap<&str, BTreeSet<&Option<String>>> = BTreeMap::new();
    for (path, layer) in files {
        above(path).for_each(|directory| {
            kinds.entry(directory).or_default().insert(layer);
        });
    }
    let mut found: BTreeMap<String, BTreeMap<String, Vec<&str>>> = BTreeMap::new();
    for (path, layer) in files {
        let Some(layer) = layer else { continue };
        let at = above(path).find(|directory| kinds[directory].len() == 1).unwrap_or(path);
        found.entry(layer.clone()).or_default().entry(at.to_owned()).or_default().push(path);
    }
    found
}

/// What is imported that leads nowhere, by how much of it there is; `resolved` holds each. What is
/// of one package is told of once, by what its name starts with.
fn lost_imports(graph: &Graph) -> Vec<String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for file in &graph.files {
        let named = &graph.references[file.references.start as usize..file.references.end as usize];
        let Some(language) = &file.language else { continue };
        let imports = language.imports();
        let start = |name: &'_ str| -> usize {
            let end = name.find(&imports.separator).filter(|end| *end > 0);
            end.filter(|end| !imports.roots.contains_key(&name[..*end])).unwrap_or(name.len())
        };
        let lost = named.iter().filter(|one| one.imported && one.target == Target::Unknown);
        for one in lost {
            let name = one.name.whole();
            *counts.entry(&name[..start(name)]).or_default() += 1;
        }
    }
    let counts = most(counts);
    counts.iter().map(|(name, count)| format!("{name} ({count})")).collect()
}

/// What is imported of a package of the project that leads to its manifest: it offers what is not
/// there, as before it is built.
fn unsure_imports(graph: &Graph) -> Vec<String> {
    let manifests: BTreeSet<&str> = graph.packages.iter().map(|one| one.path.as_str()).collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for file in graph.files.iter().filter(|file| file.language.is_some()) {
        let named = &graph.references[file.references.start as usize..file.references.end as usize];
        for one in named.iter().filter(|one| one.imported) {
            let Target::File(to) = one.target else { continue };
            if manifests.contains(&*graph.files[to as usize].path) {
                *counts.entry(one.name.whole()).or_default() += 1;
            }
        }
    }
    most(counts).iter().map(|(name, count)| format!("{name} ({count})")).collect()
}

/// Tells `each` of every one of `layers` and those inside, with the names down to it, and whether
/// it or one around it says how general it is.
fn each<'a>(
    layers: &'a [Layer],
    names: &mut Vec<String>,
    leveled: bool,
    tell: &mut impl FnMut(&[String], &'a Layer, bool),
) {
    for layer in layers {
        let leveled = leveled || layer.level.is_some();
        names.push(layer.name.clone());
        tell(names, layer, leveled);
        each(&layer.layers, names, leveled, tell);
        names.pop();
    }
}

/// Whether a check is written in the layer called `names`, or in one inside it.
fn is_held(spec: &Spec, names: &[String]) -> bool {
    spec.checks.iter().any(|check| check.layers.starts_with(names))
}

/// What is `at` a path: how many files, and of what kind, when it is a directory.
fn counted(at: &str, files: &[&str]) -> String {
    if at.ends_with('/') { format!("{at}: {}", endings(files)) } else { at.to_owned() }
}

/// How many of `files` end in what, the most first.
fn endings(files: &[&str]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for path in files {
        let name = path.rsplit('/').next().unwrap_or(path);
        *counts.entry(name.rfind('.').map_or(name, |at| &name[at..])).or_default() += 1;
    }
    let counts = most(counts);
    let counts = counts.iter().map(|(ending, count)| format!("{count} {ending}"));
    counts.collect::<Vec<_>>().join(", ")
}

/// Each of `counts`, the most first, and then by name.
fn most<T: Ord>(counts: BTreeMap<T, usize>) -> Vec<(T, usize)> {
    let mut counts: Vec<(T, usize)> = counts.into_iter().collect();
    // As they are by name already, those that are as many stay so.
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts
}

/// At most `max` of `lines` below `title`, and how many more there are.
fn section(title: &str, lines: &[String], max: usize) -> String {
    let mut said = vec![format!("{title}:")];
    said.extend(lines.iter().take(max).map(|line| format!("  {line}")));
    let more = lines.len().saturating_sub(max);
    said.extend((more > 0).then(|| format!("  and {more} more")));
    said.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::{endings, whole};

    #[test]
    fn a_directory_stands_for_what_is_in_it() {
        let (none, sdk) = (Some(String::new()), Some("sdk".to_owned()));
        let files = [
            ("a.sh", none.clone()),
            ("new/deep/a.ts", none.clone()),
            ("new/b.sql", none),
            ("sdk/graph/a.rs", None),
            ("sdk/graph/new/a.rs", sdk.clone()),
            ("sdk/lost/a.rs", sdk),
        ];
        let found = whole(&files);
        let at = |layer: &str| found[layer].keys().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(at(""), ["a.sh", "new/"]);
        assert_eq!(at("sdk"), ["sdk/graph/new/", "sdk/lost/"]);
        assert_eq!(found[""]["new/"], ["new/deep/a.ts", "new/b.sql"]);
        assert_eq!(endings(&["a/b.ts", "c.sql", "d.ts", "Makefile"]), "2 .ts, 1 .sql, 1 Makefile");
    }
}
