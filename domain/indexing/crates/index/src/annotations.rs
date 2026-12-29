//! Match current file, folder and line annotations for search and navigation.

use std::path::Path;

use anyhow::Result;
use graph::Kind;
use position::Lines;
use store::{
    Declaration,
    annotations::{Annotation, AnnotationFilter, Content, Scope, list},
};

/// Current notes for all selected files, including their parent directories.
#[derive(Default)]
pub(crate) struct Annotations(Vec<Annotation>);

impl Annotations {
    pub(crate) fn load<'a>(root: &Path, paths: impl IntoIterator<Item = &'a str>) -> Result<Self> {
        let mut sources: Vec<_> = paths.into_iter().collect();
        // An empty sources filter would load every note in the project.
        if sources.is_empty() {
            return Ok(Self::default());
        }
        sources.sort_unstable();
        sources.dedup();
        let filters =
            AnnotationFilter { sources: &sources, stale: Some(false), ..Default::default() };
        Ok(Self(list(root, &filters)?.annotations))
    }

    pub(crate) fn declaration(&self, one: &Declaration) -> Vec<String> {
        self.matching(&one.path, (one.kind != Kind::File).then_some(one.lines)).collect()
    }

    /// Match each resolved selection separately, even for several excerpts of one file.
    pub(crate) fn matching(
        &self,
        path: &str,
        lines: Option<Lines>,
    ) -> impl Iterator<Item = String> {
        self.0.iter().filter_map(move |item| describe(&item.content, path, lines))
    }
}

fn describe(note: &Content, path: &str, lines: Option<Lines>) -> Option<String> {
    let range = &note.range;
    let target = range.path.as_str();
    let location = match range.scope {
        Scope::Directory => {
            if target != "." && !path.strip_prefix(target).is_some_and(|rest| rest.starts_with('/'))
            {
                return None;
            }
            format!("{target}/")
        }
        Scope::File | Scope::Lines if target != path => return None,
        Scope::File => target.to_owned(),
        Scope::Lines => {
            let (first, last) = (range.start_line?, range.end_line?);
            if lines
                .is_some_and(|span| first > u32::from(span.last) || last < u32::from(span.first))
            {
                return None;
            }
            format!("{first}–{last}")
        }
    };
    Some(format!("{} at {location}: {}", note.group, note.note))
}
