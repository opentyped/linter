//! What a manifest inherits from.

use std::iter;

use relative_path::RelativePath;

use crate::{
    Dependency, Name, Offer, Parent, Purpose, Requirement, Source, WorkspaceId, Workspaces,
    contract, manifests::ManifestMap,
};

/// The workspaces a manifest may inherit from, the nearest first: the one it is, then those of
/// its parents by their place, then the nearest above the last of them where it says so. Whether
/// that is all it may inherit from.
#[derive(Clone, Debug)]
pub(crate) struct Ancestry {
    workspaces: Vec<WorkspaceId>,
    whole: bool,
}

impl Ancestry {
    /// What the manifest at `path`, of `manifests`, inherits from of `workspaces`.
    fn of(path: &str, manifests: &ManifestMap, workspaces: &Workspaces) -> Self {
        let above = manifests.above(path);
        let last = above.last().copied().unwrap_or(path);
        let parent = manifests.get(last).and_then(|one| one.inherits.as_ref());
        let nearest = match parent {
            Some(Parent::Nearest) => nearest(manifests, workspaces, last),
            _ => Vec::new(),
        };
        // A parent that is not followed is not known: outside the project, or come round again.
        let followed = match parent {
            Some(Parent::Nearest) => !nearest.is_empty(),
            Some(Parent::At(_) | Parent::Elsewhere) => false,
            None => true,
        };
        // What a manifest offers as a workspace it inherits itself.
        let own = iter::once(path)
            .chain(above)
            .flat_map(|manifest| workspaces.ids_at(manifest).iter().copied());
        let found: Vec<WorkspaceId> = own.chain(nearest).collect();
        let whole = followed && found.iter().all(|at| workspaces[*at].offers.is_whole());
        Self { workspaces: found, whole }
    }

    /// Compute the lineage before filling terms. The two passes use the same path order.
    pub(crate) fn apply(manifests: &mut ManifestMap, workspaces: &Workspaces) -> Vec<Self> {
        let parents =
            (&*manifests).into_iter().map(|(path, _)| Self::of(path, manifests, workspaces));
        let parents: Vec<_> = parents.collect();
        for (one, lineage) in manifests.values_mut().zip(&parents) {
            lineage.inherit(one, workspaces);
        }
        parents
    }

    fn inherit(&self, manifest: &mut contract::manifests::Manifest, workspaces: &Workspaces) {
        let offers: Vec<&Offer> =
            self.workspaces.iter().flat_map(|at| &workspaces[*at].offers).collect();
        manifest.stated().for_each(|one| self.fill(one, &offers));
    }

    /// Fills in what `one` does not say itself from `offers`, the nearer first.
    fn fill(&self, one: &mut Dependency, offers: &[&Offer]) {
        let inherited = matches!(one.source, Source::Inherited(_));
        let name = if let Source::Inherited(name) = &one.source { name } else { &one.package };
        let name = name.clone();
        if let Some(Offer { dependency: what, .. }) = offers.iter().find(|offer| offer.name == name)
        {
            if inherited {
                one.source = what.source.clone();
                one.package.clone_from(&what.package);
                // What the workspace gives another name is renamed where it is inherited too.
                if let (Name::Own(called), Name::Given(_)) = (&one.called, &what.called) {
                    one.called = Name::Given(called.clone());
                }
                one.inherited = Some(name);
            }
            if one.requirement == Requirement::Unsaid {
                one.requirement.clone_from(&what.requirement);
            }
            one.purpose = one.purpose.or(what.purpose);
        } else if !self.whole {
            if inherited {
                one.source = Source::Unknown;
            }
            if one.requirement == Requirement::Unsaid {
                one.requirement = Requirement::Unknown;
            }
        }
        one.purpose = one.purpose.or(Some(Purpose::Use));
    }

    pub(crate) fn workspaces(self) -> Vec<WorkspaceId> {
        self.workspaces
    }
}

/// The workspaces of the family of `manifests` in the nearest directory above the manifest at
/// `path` that has one, but its own.
fn nearest(manifests: &ManifestMap, workspaces: &Workspaces, path: &str) -> Vec<WorkspaceId> {
    let around = |at: &WorkspaceId| {
        let one = &workspaces[*at];
        let directory = RelativePath::new(path::directory(path));
        one.path != path && manifests.is_of_family(one) && directory.starts_with(one.directory())
    };
    let around: Vec<WorkspaceId> = workspaces.ids().filter(around).collect();
    let depth = |at: &WorkspaceId| workspaces[*at].directory().len();
    let nearest = around.iter().map(depth).max();
    around.into_iter().filter(|at| Some(depth(at)) == nearest).collect()
}
