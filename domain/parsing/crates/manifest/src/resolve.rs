//! Where what a manifest takes is taken from.

use anyhow::Result;
use word::path::parent;

use crate::pack::opentyped::packages::manifests;
use crate::{
    Dependency, Name, Pack, Requirement, Source, Version, answer::Answer, membership::Membership,
};

/// Has `one`, which the manifest at `path` states, be from where it is taken: a package of the
/// project it is by its name, then what is taken instead of one from a registry or from nowhere
/// known. What code calls one that lands on a package of the project is what that calls itself,
/// where the manifest does not rename it.
pub(crate) fn resolve(
    one: &mut Dependency,
    path: &str,
    membership: &Membership,
    pack: &Pack,
) -> Result<()> {
    if matches!(one.source, Source::Member | Source::Linked) {
        one.source = named(one, path, membership, pack)?;
    }
    if matches!(one.source, Source::Registry | Source::Unknown) {
        one.source = replaced(one, path, membership, pack)?.unwrap_or_else(|| one.source.clone());
    }
    let Source::Local(directory) = &one.source else { return Ok(()) };
    let mut there = membership.manifests().in_directory(directory);
    if let Some((_, here)) = there.next().filter(|_| matches!(one.called, Name::Own(_))) {
        one.called = here.called.clone().map_or(Name::Namespaced, Name::Own);
    }
    Ok(())
}

/// Where the package of the project that `one`, stated at `path`, is by its name is: the one
/// beside it of that name, else the one in the project, when it is by name; when together, the
/// one beside it where it fits, else a registry.
fn named(one: &Dependency, path: &str, membership: &Membership, pack: &Pack) -> Result<Source> {
    let all = membership.manifests().find_by_name(&one.package);
    let (near, far): (Vec<_>, Vec<_>) = all.partition(|(it, _)| membership.beside(it, path));
    Ok(match (&one.source, near.as_slice(), far.as_slice()) {
        (Source::Linked, [(it, said)], _) => {
            let links = membership.links(path);
            together(it, said, &one.requirement, links, pack)?
        }
        (Source::Linked, [], _) => Source::Registry,
        (Source::Member, [(it, _)], _) | (Source::Member, [], [(it, _)]) => {
            Source::Local(parent(it).to_owned())
        }
        _ => Source::Unknown,
    })
}

/// Where the manifest at `path`, which says `said`, is taken from, when `needed` is what will do
/// and its workspaces `link` what fits.
fn together(
    path: &str,
    said: &manifests::Package,
    needed: &Requirement,
    links: Answer,
    pack: &Pack,
) -> Result<Source> {
    let own = match &said.version {
        Version::Said(version) => Some(version.as_str()),
        Version::Unsaid => None,
        Version::Unknown => return Ok(Source::Unknown),
    };
    let Requirement::Said(needed) = needed else { return Ok(Source::Unknown) };
    Ok(match pack.fits(own, needed)?.and(links) {
        Answer::Yes => Source::Local(parent(path).to_owned()),
        Answer::No => Source::Registry,
        Answer::Unknown => Source::Unknown,
    })
}

/// Where `one`, stated at `path`, is taken from instead, when the first replacement in force for
/// it holds; not known when it may hold.
fn replaced(
    one: &Dependency,
    path: &str,
    membership: &Membership,
    pack: &Pack,
) -> Result<Option<Source>> {
    let replacements = membership.replacements(path);
    for it in replacements.into_iter().filter(|it| it.by.package == one.package) {
        let source = match &it.by.source {
            Source::Member => named(&it.by, path, membership, pack)?,
            source => source.clone(),
        };
        if !matches!(source, Source::Local(_) | Source::Address(_)) {
            continue;
        }
        let of = match (&it.version, &one.requirement) {
            (Version::Unsaid, _) => Answer::Yes,
            (Version::Said(of), Requirement::Said(needed)) if of == needed => Answer::Yes,
            (Version::Said(_), _) => Answer::No,
            (Version::Unknown, _) => Answer::Unknown,
        };
        let fits = if it.when_fits {
            fits(&it.by, &one.requirement, membership, pack)?
        } else {
            Answer::Yes
        };
        match of.and(fits) {
            Answer::No => {}
            Answer::Yes => return Ok(Some(source)),
            Answer::Unknown => return Ok(Some(Source::Unknown)),
        }
    }
    Ok(None)
}

/// Whether the package in the directory `by` is taken from is what `needed` asks for.
fn fits(
    by: &Dependency,
    needed: &Requirement,
    membership: &Membership,
    pack: &Pack,
) -> Result<Answer> {
    let Source::Local(directory) = &by.source else { return Ok(Answer::Unknown) };
    let mut there = membership.manifests().in_directory(directory);
    match (there.next().map(|(_, it)| &it.version), needed) {
        (Some(Version::Said(own)), Requirement::Said(needed)) => pack.fits(Some(own), needed),
        _ => Ok(Answer::Unknown),
    }
}
