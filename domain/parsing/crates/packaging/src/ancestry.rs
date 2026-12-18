//! What a manifest inherits from.

use std::iter;

use word::path::{parent, within};

use crate::pack::opentyped::packages::manifests;
use crate::{
    Dependency, Name, Offer, Parent, Purpose, Requirement, Source, Workspace, contract,
    manifests::ManifestMap,
};

/// The workspaces a manifest may inherit from, the nearest first: the one it is, then those of
/// its parents by their place, then the nearest above the last of them where it says so. Whether
/// that is all it may inherit from.
#[derive(Clone, Debug)]
pub(crate) struct Ancestry {
    /// By their place in the project's workspaces.
    workspaces: Vec<usize>,
    whole: bool,
}

impl Ancestry {
    /// What the manifest at `path`, of `manifests`, inherits from of `workspaces`.
    pub(crate) fn of(path: &str, manifests: &ManifestMap, workspaces: &[Workspace]) -> Self {
        let above = manifests.above(path);
        let last = above.last().copied().unwrap_or(path);
        // What a manifest offers as a workspace it inherits itself.
        let mut found = Vec::new();
        for manifest in iter::once(path).chain(above) {
            found.extend((0..workspaces.len()).filter(|at| workspaces[*at].path == manifest));
        }
        // A parent that is not followed is not known: outside the project, or come round again.
        let mut whole = match manifests.get(last).and_then(|one| one.inherits.as_ref()) {
            Some(Parent::Nearest) => {
                let nearest = nearest(manifests, workspaces, last);
                found.extend(&nearest);
                !nearest.is_empty()
            }
            Some(Parent::At(_) | Parent::Elsewhere) => false,
            None => true,
        };
        whole &= found.iter().all(|at| workspaces[*at].says.offers.is_whole());
        Self { workspaces: found, whole }
    }

    /// The same, filled in with what `manifest` does not say itself of what it takes.
    pub(crate) fn inherit(
        &self,
        mut manifest: manifests::Package,
        workspaces: &[Workspace],
    ) -> manifests::Package {
        let offers: Vec<&Offer> =
            self.workspaces.iter().flat_map(|at| &workspaces[*at].says.offers).collect();
        contract::stated(&mut manifest).for_each(|one| self.fill(one, &offers));
        manifest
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

    pub(crate) fn workspaces(self) -> Vec<usize> {
        self.workspaces
    }
}

/// The workspaces of the family of `manifests` in the nearest directory above the manifest at
/// `path` that has one, but its own.
fn nearest(manifests: &ManifestMap, workspaces: &[Workspace], path: &str) -> Vec<usize> {
    let around = |at: &usize| {
        let one = &workspaces[*at];
        one.path != path && manifests.speaks(one) && within(one.directory(), parent(path))
    };
    let around: Vec<usize> = (0..workspaces.len()).filter(around).collect();
    let depth = |at: &usize| workspaces[*at].directory().len();
    let nearest = around.iter().map(depth).max();
    around.into_iter().filter(|at| Some(depth(at)) == nearest).collect()
}
