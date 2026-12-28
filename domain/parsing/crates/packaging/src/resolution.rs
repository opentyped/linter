//! The resolution of a dependency: where what a manifest takes is taken from.

use anyhow::Result;

use crate::{
    Dependency, Linking, Name, Pack, Reach, Replacement, Requirement, Source, Version, Workspace,
    contract::manifests::Fit, manifests::ManifestMap, membership::Membership,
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
    let resolver = Resolver { path, manifests, membership, pack };
    if matches!(one.source, Source::Member | Source::Linked) {
        one.source = resolver.named(one)?;
    }
    if matches!(one.source, Source::Registry | Source::Unknown)
        && let Some(source) = resolver.replacement(one)?
    {
        one.source = source;
    }
    let Source::Local(directory) = &one.source else { return Ok(()) };
    let mut there = manifests.in_directory(directory);
    if let Some((_, here)) = there.next().filter(|_| matches!(one.called, Name::Own(_))) {
        one.called = here.called.clone().map_or(Name::Namespaced, Name::Own);
    }
    Ok(())
}

/// Resolve both dependencies and their replacements from the declaring manifest's workspaces.
struct Resolver<'a> {
    path: &'a str,
    manifests: &'a ManifestMap,
    membership: &'a Membership<'a>,
    pack: &'a Pack,
}

impl Resolver<'_> {
    /// Prefer a unique workspace member. Only an explicit member can fall back to a unique
    /// package elsewhere in the project.
    fn named(&self, one: &Dependency) -> Result<Source> {
        let all = self.manifests.find_by_name(&one.package);
        let (near, far): (Vec<_>, Vec<_>) =
            all.partition(|(it, _)| self.membership.shares_workspace(it, self.path));
        Ok(match (&one.source, near.as_slice(), far.as_slice()) {
            (Source::Linked, [(it, said)], _) => {
                self.linked(it, &said.version, &one.requirement)?
            }
            (Source::Linked, [], _) => Source::Registry,
            (Source::Member, [(it, _)], _) | (Source::Member, [], [(it, _)]) => {
                Source::Local(path::directory(it).to_owned())
            }
            _ => Source::Unknown,
        })
    }

    /// Link a workspace member only when its version fits and the workspace permits it.
    fn linked(&self, found: &str, version: &Version, requirement: &Requirement) -> Result<Source> {
        let own = match version {
            Version::Said(version) => Some(version.as_str()),
            Version::Unsaid => None,
            Version::Unknown => return Ok(Source::Unknown),
        };
        let Requirement::Said(requirement) = requirement else { return Ok(Source::Unknown) };
        let linked = match self.membership.linking(self.path) {
            Linking::WhenFits => Fit::Yes,
            Linking::Never => Fit::No,
            Linking::Unknown => Fit::Unknown,
        };
        Ok(match self.pack.fits(own, requirement)?.and(linked) {
            Fit::Yes => Source::Local(path::directory(found).to_owned()),
            Fit::No => Source::Registry,
            Fit::Unknown => Source::Unknown,
        })
    }

    /// The first applicable replacement decides the source, even when its fit is uncertain.
    fn replacement(&self, one: &Dependency) -> Result<Option<Source>> {
        for it in self.replacements().into_iter().filter(|it| it.by.package == one.package) {
            let source = match &it.by.source {
                Source::Member => self.named(&it.by)?,
                source => source.clone(),
            };
            if !matches!(source, Source::Local(_) | Source::Address(_)) {
                continue;
            }
            let of = match (&it.version, &one.requirement) {
                (Version::Unsaid, _) => Fit::Yes,
                (Version::Said(of), Requirement::Said(requirement)) if of == requirement => {
                    Fit::Yes
                }
                (Version::Said(_), _) => Fit::No,
                (Version::Unknown, _) => Fit::Unknown,
            };
            let fits =
                if it.when_fits { self.fits(&it.by.source, &one.requirement)? } else { Fit::Yes };
            match of.and(fits) {
                Fit::No => {}
                Fit::Yes => return Ok(Some(source)),
                Fit::Unknown => return Ok(Some(Source::Unknown)),
            }
        }
        Ok(None)
    }

    /// The nearest workspaces' replacements, then their roots', then fellow members' for a
    /// joint workspace. Outside a workspace, only the declaring manifest's replacements apply.
    fn replacements(&self) -> Vec<&Replacement> {
        let around: Vec<&Workspace> = self.membership.workspaces(self.path).collect();
        let nearest = around.iter().map(|one| one.directory()).max_by_key(|it| it.len());
        let Some(nearest) = nearest else {
            let own = self.manifests.get(self.path);
            return own.into_iter().flat_map(|one| &one.replacements).collect();
        };
        let there: Vec<&Workspace> =
            around.into_iter().filter(|one| one.directory() == nearest).collect();
        let said = there.iter().flat_map(|one| &one.replacements);
        let roots = self.manifests.in_directory(nearest).flat_map(|(_, one)| &one.replacements);
        let joint = there.iter().any(|one| one.reach == Reach::Workspace);
        let fellows =
            |(one, _): &(&String, _)| joint && self.membership.shares_workspace(one, self.path);
        let fellows = self.manifests.into_iter().filter(fellows);
        said.chain(roots).chain(fellows.flat_map(|(_, one)| &one.replacements)).collect()
    }

    /// Whether the replacement's declared local source satisfies the requested version.
    fn fits(&self, source: &Source, requirement: &Requirement) -> Result<Fit> {
        let Source::Local(directory) = source else { return Ok(Fit::Unknown) };
        let mut there = self.manifests.in_directory(directory);
        match (there.next().map(|(_, it)| &it.version), requirement) {
            (Some(Version::Said(own)), Requirement::Said(requirement)) => {
                self.pack.fits(Some(own), requirement)
            }
            _ => Ok(Fit::Unknown),
        }
    }
}
