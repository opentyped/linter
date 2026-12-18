//! Where what a manifest takes is taken from.

use anyhow::Result;
use relative_path::RelativePath;

use crate::pack::contract::{self, manifests::Fit};
use crate::{
    Dependency, Linking, Name, Pack, Reach, Replacement, Requirement, Source, Version, Workspace,
    manifests::ManifestMap, membership::Membership,
};

/// Has `one`, which the manifest at `path` of `manifests` states, be from where it is taken: a
/// package of the project it is by its name, then what is taken instead of one from a registry or
/// from nowhere known. What code calls one that lands on a package of the project is what that
/// calls itself, where the manifest does not rename it.
pub(crate) fn resolve(
    one: &mut Dependency,
    path: &str,
    manifests: &ManifestMap,
    membership: &Membership,
    pack: &Pack,
) -> Result<()> {
    if matches!(one.source, Source::Member | Source::Linked) {
        one.source = named(one, path, manifests, membership, pack)?;
    }
    if matches!(one.source, Source::Registry | Source::Unknown) {
        let replaced = replaced(one, path, manifests, membership, pack)?;
        one.source = replaced.unwrap_or_else(|| one.source.clone());
    }
    let Source::Local(directory) = &one.source else { return Ok(()) };
    let mut there = manifests.in_directory(directory);
    if let Some((_, here)) = there.next().filter(|_| matches!(one.called, Name::Own(_))) {
        one.called = here.called.clone().map_or(Name::Namespaced, Name::Own);
    }
    Ok(())
}

/// Where the package of the project that `one`, stated at `path`, is by its name is: the one of
/// that name that shares a workspace with it, else the one in the project, when it is by name;
/// when together, the one that shares a workspace with it where it fits, else a registry.
fn named(
    one: &Dependency,
    path: &str,
    manifests: &ManifestMap,
    membership: &Membership,
    pack: &Pack,
) -> Result<Source> {
    let all = manifests.find_by_name(&one.package);
    let (near, far): (Vec<_>, Vec<_>) =
        all.partition(|(it, _)| membership.shares_workspace(it, path));
    Ok(match (&one.source, near.as_slice(), far.as_slice()) {
        (Source::Linked, [(it, said)], _) => {
            together(it, said, &one.requirement, membership.linking(path), pack)?
        }
        (Source::Linked, [], _) => Source::Registry,
        (Source::Member, [(it, _)], _) | (Source::Member, [], [(it, _)]) => Source::Local(
            RelativePath::new(it).parent().map_or("", RelativePath::as_str).to_owned(),
        ),
        _ => Source::Unknown,
    })
}

/// Where the manifest at `found`, which says `said`, is taken from, when `requirement` is what will
/// do and its workspaces take a member as `linking` says.
fn together(
    found: &str,
    said: &contract::manifests::Manifest,
    requirement: &Requirement,
    linking: Linking,
    pack: &Pack,
) -> Result<Source> {
    let own = match &said.version {
        Version::Said(version) => Some(version.as_str()),
        Version::Unsaid => None,
        Version::Unknown => return Ok(Source::Unknown),
    };
    let Requirement::Said(requirement) = requirement else { return Ok(Source::Unknown) };
    let linked = match linking {
        Linking::WhenFits => Fit::Yes,
        Linking::Never => Fit::No,
        Linking::Unknown => Fit::Unknown,
    };
    Ok(match pack.fits(own, requirement)?.and(linked) {
        Fit::Yes => Source::Local(
            RelativePath::new(found).parent().map_or("", RelativePath::as_str).to_owned(),
        ),
        Fit::No => Source::Registry,
        Fit::Unknown => Source::Unknown,
    })
}

/// Where `one`, stated at `path`, is taken from instead, when the first replacement in force for
/// it holds; not known when it may hold.
fn replaced(
    one: &Dependency,
    path: &str,
    manifests: &ManifestMap,
    membership: &Membership,
    pack: &Pack,
) -> Result<Option<Source>> {
    let replacements = replacements(path, manifests, membership);
    for it in replacements.into_iter().filter(|it| it.by.package == one.package) {
        let source = match &it.by.source {
            Source::Member => named(&it.by, path, manifests, membership, pack)?,
            source => source.clone(),
        };
        if !matches!(source, Source::Local(_) | Source::Address(_)) {
            continue;
        }
        let of = match (&it.version, &one.requirement) {
            (Version::Unsaid, _) => Fit::Yes,
            (Version::Said(of), Requirement::Said(requirement)) if of == requirement => Fit::Yes,
            (Version::Said(_), _) => Fit::No,
            (Version::Unknown, _) => Fit::Unknown,
        };
        let fits =
            if it.when_fits { fits(&it.by, &one.requirement, manifests, pack)? } else { Fit::Yes };
        match of.and(fits) {
            Fit::No => {}
            Fit::Yes => return Ok(Some(source)),
            Fit::Unknown => return Ok(Some(Source::Unknown)),
        }
    }
    Ok(None)
}

/// What the manifest at `path` of `manifests` takes instead of what it asks for, the first that
/// holds deciding: what its workspaces in the deepest directory that has one say, then the
/// manifests there, then where one of those workspaces is joint, those that share a
/// workspace with it. Its own, where it is in none.
fn replacements<'a>(
    path: &str,
    manifests: &'a ManifestMap,
    membership: &Membership<'a>,
) -> Vec<&'a Replacement> {
    let around: Vec<&Workspace> = membership.workspaces(path).collect();
    let Some(nearest) = around.iter().map(|one| one.directory()).max_by_key(|it| it.len()) else {
        return manifests.get(path).into_iter().flat_map(|one| &one.replacements).collect();
    };
    let there: Vec<&Workspace> =
        around.into_iter().filter(|one| one.directory() == nearest).collect();
    let said = there.iter().flat_map(|one| &one.replacements);
    let roots = manifests.in_directory(nearest).flat_map(|(_, one)| &one.replacements);
    let joint = there.iter().any(|one| one.reach == Reach::Workspace);
    let fellows = |(one, _): &(&String, _)| joint && membership.shares_workspace(one, path);
    let fellows = manifests.into_iter().filter(fellows);
    said.chain(roots).chain(fellows.flat_map(|(_, one)| &one.replacements)).collect()
}

/// Whether the package of `manifests` in the directory `by` is taken from is one that
/// `requirement` takes.
fn fits(
    by: &Dependency,
    requirement: &Requirement,
    manifests: &ManifestMap,
    pack: &Pack,
) -> Result<Fit> {
    let Source::Local(directory) = &by.source else { return Ok(Fit::Unknown) };
    let mut there = manifests.in_directory(directory);
    match (there.next().map(|(_, it)| &it.version), requirement) {
        (Some(Version::Said(own)), Requirement::Said(requirement)) => {
            pack.fits(Some(own), requirement)
        }
        _ => Ok(Fit::Unknown),
    }
}
