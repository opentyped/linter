//! Match policy evidence against the exact reference sequence that the rule saw.
use std::collections::{BTreeSet, HashMap};

use anyhow::{Context as _, Result};
use error::Error;
use graph::{FileId, Reference, Target};
use relative_path::RelativePath;
use spec::layer::Places;

use crate::{Finding, Report, Repository};

/// A scoped check keeps the original locations of incoming violations.
pub struct Inspection {
    /// Findings after comment and spec exceptions have been applied.
    pub report: Report,
    /// Rules that returned only locations for findings outside the requested path.
    pub untraced: BTreeSet<String>,
}

pub(crate) struct Scope<'g> {
    path: &'g str,
    stem: Option<spec::Path>,
    repository: &'g Repository,
    sites: HashMap<&'g str, Vec<&'g Reference>>,
    pub untraced: BTreeSet<String>,
}

impl<'g> Scope<'g> {
    pub(crate) fn new(repository: &'g Repository, places: &Places, path: &'g str) -> Self {
        let path = if path == "." { "" } else { path };
        let stem = places.file(path).and_then(spec::layer::File::stem);
        Self { path, stem, repository, sites: HashMap::new(), untraced: BTreeSet::new() }
    }

    pub(crate) fn direct(&self, finding: &Finding) -> bool {
        // A file and its sibling directory may represent the same module.
        finding.concerns(self.path)
            || self.stem.as_ref().is_some_and(|stem| stem.as_str() == finding.path)
    }

    pub(crate) fn includes(
        &mut self,
        finding: &Finding,
        references: Option<&[u32]>,
    ) -> Result<bool> {
        let direct = self.direct(finding);
        match references {
            None if !direct => {
                self.untraced.insert(finding.rule.clone());
                Ok(false)
            }
            None | Some([]) => Ok(direct),
            Some(indices) => Ok(self.incoming(finding, indices)? || direct),
        }
    }

    fn incoming(&mut self, finding: &Finding, indices: &[u32]) -> Result<bool> {
        let invalid = || {
            Error::failed_precondition(format!(
                "Rule `{}` returned an invalid reference for {}. Check its module and lock.",
                finding.rule, finding.path
            ))
        };
        let graph = &self.repository.graph;
        let file = graph.file(&finding.path).with_context(invalid)?;
        let sites = self
            .sites
            .entry(&file.path)
            .or_insert_with(|| self.repository.references(file).collect());
        let selected =
            |id: FileId| RelativePath::new(&graph.files[id.index()].path).starts_with(self.path);
        let mut matched = false;
        for &index in indices {
            let site = sites.get(index as usize).with_context(invalid)?;
            matched |= match &site.target {
                Target::Several(group) => group.iter().copied().any(selected),
                target => target.file().is_some_and(selected),
            };
        }
        Ok(matched)
    }
}
