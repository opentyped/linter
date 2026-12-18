//! Which manifests are worked on together.

use std::collections::BTreeMap;

use pathfinding::prelude::dfs_reach;

use crate::manifests::ManifestMap;
use crate::{Linking, Workspace, WorkspaceId, Workspaces};

/// Which of a family's manifests are members of which workspaces: those a workspace's globs take,
/// and those of a member that is a workspace itself, however deep.
pub(crate) struct Membership<'a> {
    workspaces: &'a Workspaces,
    /// The workspaces each manifest is a member of.
    of: BTreeMap<&'a str, Vec<WorkspaceId>>,
}

impl<'a> Membership<'a> {
    /// Who of `manifests` is a member of which of `workspaces`.
    pub(crate) fn of(manifests: &'a ManifestMap, workspaces: &'a Workspaces) -> Self {
        let direct: BTreeMap<WorkspaceId, Vec<&str>> =
            workspaces.ids().map(|at| (at, taken(manifests, &workspaces[at]))).collect();
        // The workspaces its members are, by their manifests' paths.
        let nested = |at: &WorkspaceId| {
            let members = &direct[at];
            workspaces.ids().filter(move |one| members.contains(&workspaces[*one].path.as_str()))
        };
        let mut of: BTreeMap<&str, Vec<WorkspaceId>> = BTreeMap::new();
        for at in workspaces.ids() {
            let reached = dfs_reach(at, nested);
            let mut members: Vec<&str> =
                reached.flat_map(|one| direct[&one].iter().copied()).collect();
            members.sort_unstable();
            members.dedup();
            for member in members {
                of.entry(member).or_default().push(at);
            }
        }
        Self { workspaces, of }
    }

    /// Which workspaces the manifest at `path` is a member of.
    pub(crate) fn workspaces_of(&self, path: &str) -> &[WorkspaceId] {
        self.of.get(path).map_or(&[], Vec::as_slice)
    }

    /// Whether the manifests at `path` and at `other` are members of one workspace.
    pub(crate) fn shares_workspace(&self, path: &str, other: &str) -> bool {
        self.workspaces_of(path).iter().any(|at| self.workspaces_of(other).contains(at))
    }

    /// Whether the workspaces of the manifest at `path` take a member where its version fits. Two
    /// that do not say the same are of two managers, and which is used is not known.
    pub(crate) fn linking(&self, path: &str) -> Linking {
        let mut said = self.workspaces(path).map(|one| one.linking);
        match said.next() {
            Some(first) if said.all(|one| one == first) => first,
            _ => Linking::Unknown,
        }
    }

    /// The workspaces the manifest at `path` is a member of.
    pub(crate) fn workspaces(&self, path: &str) -> impl Iterator<Item = &'a Workspace> {
        self.workspaces_of(path).iter().map(|at| &self.workspaces[*at])
    }
}

/// The manifests of `manifests` that the globs of `workspace` take itself: none of another family.
fn taken<'a>(manifests: &'a ManifestMap, workspace: &Workspace) -> Vec<&'a str> {
    if !manifests.is_of_family(workspace) {
        return Vec::new();
    }
    let paths = manifests.into_iter().map(|(path, _)| path.as_str());
    paths.filter(|path| workspace.takes(path)).collect()
}
