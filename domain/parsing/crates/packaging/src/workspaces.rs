//! The workspaces of a project.

use std::{
    collections::BTreeMap,
    fmt,
    ops::{Deref, Index},
    slice,
};

use crate::Workspace;

/// What says which packages of a project are worked on together: its manifests that say so, and
/// its workspace files.
#[derive(Clone, Default)]
pub struct Workspaces {
    ordered: Vec<Workspace>,
    by_path: BTreeMap<String, Vec<WorkspaceId>>,
}

/// Which of a project's Workspaces one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkspaceId(usize);

impl Workspaces {
    /// Which each of them is, in order.
    pub(crate) fn ids(&self) -> impl Iterator<Item = WorkspaceId> + use<> {
        (0..self.ordered.len()).map(WorkspaceId)
    }

    /// One manifest may declare multiple workspaces. Keep every declaration in order.
    pub(crate) fn ids_at(&self, path: &str) -> &[WorkspaceId] {
        self.by_path.get(path).map_or(&[], Vec::as_slice)
    }

    /// Those whose file is at `path`.
    pub fn find_by_path<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a Workspace> {
        self.ids_at(path).iter().map(|id| &self[*id])
    }
}

impl Extend<Workspace> for Workspaces {
    fn extend<I: IntoIterator<Item = Workspace>>(&mut self, iter: I) {
        for one in iter {
            let id = WorkspaceId(self.ordered.len());
            self.by_path.entry(one.path.clone()).or_default().push(id);
            self.ordered.push(one);
        }
    }
}

impl fmt::Debug for Workspaces {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Workspaces").field(&self.ordered).finish()
    }
}

impl Index<WorkspaceId> for Workspaces {
    type Output = Workspace;

    fn index(&self, index: WorkspaceId) -> &Workspace {
        &self.ordered[index.0]
    }
}

impl Deref for Workspaces {
    type Target = [Workspace];

    fn deref(&self) -> &[Workspace] {
        &self.ordered
    }
}

impl<'a> IntoIterator for &'a Workspaces {
    type Item = &'a Workspace;
    type IntoIter = slice::Iter<'a, Workspace>;

    fn into_iter(self) -> Self::IntoIter {
        self.ordered.iter()
    }
}
