//! Read-only selections shared by search, structure, source and change analysis.
mod expand;
mod impact;
mod outline;
mod page;
mod rank;
mod search;
mod text;

use crate::{Index, storage::Storage};
use anyhow::{Result, ensure};
use download::Cache;
use error::Kind;
use page::Item;
pub use page::Page;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Root;
use std::{
    ops::Deref,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

/// Retain one project's index across graph queries. Line windows need only the working tree.
#[derive(Default)]
pub struct Navigator {
    recent: Mutex<Option<Arc<Index>>>,
}

impl Navigator {
    /// Start without an open index.
    #[must_use]
    pub const fn new() -> Self {
        Self { recent: Mutex::new(None) }
    }

    /// Resolve a selection under the caller's project directory.
    ///
    /// # Errors
    /// Invalid selection, unavailable source or a failed index refresh.
    pub fn answer(&self, directory: &Path, cache: &Cache, query: Navigation) -> Result<Page> {
        query.select(directory, cache, || {
            let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
            let (index, _) = Index::open_or_refresh(directory, cache, recent.take())?;
            *recent = Some(Arc::clone(&index));
            drop(recent);
            Ok(index)
        })
    }
}

/// Public navigation requests. All returned targets are relative to the repository root.
#[derive(Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Navigation {
    /// Find code by symbol, path or intent (for example, "entry point"). Use a qualified name for one exact target. Pass targets to `code_expand` for source.
    CodeSearch {
        /// Name, path, text or question.
        query: String,
        /// Restrict to this file or directory.
        within: Option<String>,
        /// Results per page, 1–100. Default 20.
        #[schema(minimum = 1, maximum = 100)]
        #[schemars(range(min = 1, max = 100))]
        limit: Option<usize>,
        /// Continuation offset from the previous page. Keep all other arguments unchanged.
        #[schema(minimum = 0, maximum = 100_000)]
        #[schemars(range(min = 0, max = 100_000))]
        offset: Option<usize>,
    },
    /// Browse directories, files or types without source. Use `["."]` for the root or kind="function" for package functions.
    CodeOutline {
        /// Repository paths or selections from another result.
        #[schema(min_items = 1, max_items = 25)]
        #[schemars(length(min = 1, max = 25))]
        targets: Vec<String>,
        /// Declaration kind, file or directory.
        kind: Option<String>,
        /// Containment depth.
        depth: Option<u32>,
        /// Continuation offset from the previous page. Keep all other arguments unchanged.
        offset: Option<usize>,
    },
    /// Read selected code with surrounding signatures and consumers. Only resolved dependencies expand with depth. Possible uses are name matches.
    CodeExpand {
        /// Files, qualified names or path:line selections. Up to 25.
        #[schema(min_items = 1, max_items = 25)]
        #[schemars(length(min = 1, max = 25))]
        targets: Vec<String>,
        /// Dependency levels of source beyond the selection, 0–3. Default 0.
        #[schema(minimum = 0, maximum = 3)]
        #[schemars(range(min = 0, max = 3))]
        depth: Option<u32>,
        /// Return only the exact path:line targets with 0–30 lines on each side. Lines start at 1.
        /// Omit depth or set it to 0. Long lines may be clipped to keep each excerpt together.
        #[schema(minimum = 0, maximum = 30)]
        #[schemars(range(min = 0, max = 30))]
        context: Option<u32>,
        /// Continuation offset from the previous page. Keep all other arguments unchanged.
        offset: Option<usize>,
    },
    /// Trace downstream consumers and affected tests before changing selected files or symbols.
    CodeImpact {
        /// Repository paths or selections from another result.
        #[schema(min_items = 1, max_items = 25)]
        #[schemars(length(min = 1, max = 25))]
        targets: Vec<String>,
        /// Consumer depth, 1–10. Default 3.
        #[schema(minimum = 1, maximum = 10)]
        #[schemars(range(min = 1, max = 10))]
        depth: Option<u32>,
        /// Continuation offset from the previous page. Keep all other arguments unchanged.
        offset: Option<usize>,
    },
}

impl Navigation {
    /// Return a complete page, including continuation when more items exist.
    ///
    /// # Errors
    /// Invalid selection or unavailable index.
    pub fn answer(self, index: &Index) -> Result<Page> {
        self.select(&index.root.here, &index.cache, || Ok(index))
    }

    fn select<I: Deref<Target = Index>>(
        self,
        directory: &Path,
        cache: &Cache,
        open: impl FnOnce() -> Result<I>,
    ) -> Result<Page> {
        if let Self::CodeExpand { targets, depth, context: Some(radius), offset } = self {
            validate(&targets)?;
            ensure!(
                depth.unwrap_or_default() == 0,
                Kind::InvalidArgument.message("context requires depth 0")
            );
            ensure!(radius <= 30, Kind::InvalidArgument.message("context must be 0–30"));
            let root = Root::repository(directory, Storage::has_arch)?;
            let storage = Storage::of(&root.directory, cache);
            // A cold line preview must never create a database or refresh the index.
            store::local::inspect(storage.directory())?;
            let files = storage.entries(&root.directory)?;
            let selection = source::Builtins::selection(&files, &root.directory)?;
            let mut items =
                text::Reader::new(&root.directory).context(&selection.read, &targets, radius)?;
            expand::annotate(&root.directory, &mut items)?;
            return Ok(Page::source(items, offset, false));
        }
        let index = open()?;
        self.indexed(&index)
    }

    fn indexed(self, index: &Index) -> Result<Page> {
        let _snapshot = crate::lock::Lock::read(&index.storage)?;
        let page = match self {
            Self::CodeSearch { query, within, limit, offset } => search::page(
                index,
                &query,
                within.as_deref(),
                limit.unwrap_or(20),
                offset.unwrap_or_default(),
            )?,
            Self::CodeOutline { targets, kind, depth, offset } => {
                validate(&targets)?;
                Page::outline(outline::answer(index, &targets, kind.as_deref(), depth)?, offset)
            }
            Self::CodeExpand { targets, depth, offset, .. } => {
                validate(&targets)?;
                let depth = depth.unwrap_or_default();
                ensure!(depth <= 3, Kind::InvalidArgument.message("source depth must be 0–3"));
                let (items, limited) = expand::answer(index, &targets, depth)?;
                Page::source(items, offset, limited)
            }
            Self::CodeImpact { targets, depth, offset } => {
                validate(&targets)?;
                let depth = depth.unwrap_or(3);
                ensure!(
                    (1..=10).contains(&depth),
                    Kind::InvalidArgument.message("consumer depth must be 1–10")
                );
                Page::outline(impact::answer(index, &targets, depth)?, offset)
            }
        };
        Ok(page)
    }
}

fn validate(targets: &[String]) -> Result<()> {
    ensure!(
        (1..=25).contains(&targets.len()) && targets.iter().all(|s| !s.trim().is_empty()),
        Kind::InvalidArgument.message("select 1–25 targets")
    );
    Ok(())
}
