//! Where what a manifest takes is taken from.

use anyhow::Result;
use word::path::parent;

use crate::{Dependency, Manifest, Pack, Source, Version, answer::Answer, membership::Membership};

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
    if matches!(one.source, Source::Project | Source::Together) {
        one.source = named(one, path, membership, pack)?;
    }
    if matches!(one.source, Source::Registry | Source::Unknown) {
        one.source = replaced(one, path, membership, pack)?.unwrap_or_else(|| one.source.clone());
    }
    let Source::Directory(directory) = &one.source else { return Ok(()) };
    let mut there = membership.manifests().in_directory(directory);
    if let Some((_, here)) = there.next().filter(|_| !one.renamed && one.called.is_some()) {
        one.called.clone_from(&here.called);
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
        (Source::Together, [(it, said)], _) => {
            let links = membership.links(path);
            together(it, said, &one.version, links, pack)?
        }
        (Source::Together, [], _) => Source::Registry,
        (Source::Project, [(it, _)], _) | (Source::Project, [], [(it, _)]) => {
            Source::Directory(parent(it).to_owned())
        }
        _ => Source::Unknown,
    })
}

/// Where the manifest at `path`, which says `said`, is taken from, when `needed` is what will do
/// and its workspaces `link` what fits.
fn together(
    path: &str,
    said: &Manifest,
    needed: &Version,
    links: Answer,
    pack: &Pack,
) -> Result<Source> {
    let own = match &said.version {
        Version::Is(version) => Some(version.as_str()),
        Version::Unsaid => None,
        Version::Unknown => return Ok(Source::Unknown),
    };
    let Version::Is(needed) = needed else { return Ok(Source::Unknown) };
    Ok(match pack.fits(own, needed)?.and(links) {
        Answer::Yes => Source::Directory(parent(path).to_owned()),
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
            Source::Project => named(&it.by, path, membership, pack)?,
            source => source.clone(),
        };
        if !matches!(source, Source::Directory(_) | Source::Address(_)) {
            continue;
        }
        let of = match &it.of {
            Version::Unsaid => Answer::Yes,
            Version::Is(_) if it.of == one.version => Answer::Yes,
            Version::Is(_) => Answer::No,
            Version::Unknown => Answer::Unknown,
        };
        let fits =
            if it.fitting { fits(&it.by, &one.version, membership, pack)? } else { Answer::Yes };
        match of.and(fits) {
            Answer::No => {}
            Answer::Yes => return Ok(Some(source)),
            Answer::Unknown => return Ok(Some(Source::Unknown)),
        }
    }
    Ok(None)
}

/// Whether the package in the directory `by` is taken from is what `needed` asks for.
fn fits(by: &Dependency, needed: &Version, membership: &Membership, pack: &Pack) -> Result<Answer> {
    let Source::Directory(directory) = &by.source else { return Ok(Answer::Unknown) };
    let mut there = membership.manifests().in_directory(directory);
    match (there.next().map(|(_, it)| &it.version), needed) {
        (Some(Version::Is(own)), Version::Is(needed)) => pack.fits(Some(own), needed),
        _ => Ok(Answer::Unknown),
    }
}
