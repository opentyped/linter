//! Finds its way in a codebase, for people and scripts.

use std::{io::stdout, num::NonZeroUsize, path::Path, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use clap::Subcommand;
use download::Cache;
use index::{Embeddings, Index, Watcher, search::Query};
use itertools::Itertools;
use serde::Serialize;
use serde_json::{Value, json};
use store::embedding::{Cluster, project_clusters};

#[derive(Subcommand)]
pub(crate) enum Search {
    /// Install the pinned model and index code, documents, annotations and the catalog.
    Init,
    /// Refresh the project with the installed model and show up to K semantic groups.
    /// Use --json for all members, sources, revisions and links between groups.
    Clusters { k: NonZeroUsize },
    /// Keep the index as the code is for as long as this runs: every answer is quick then.
    Watch,
    #[command(flatten)]
    Query(Query),
}

impl Search {
    pub(super) fn run(self, directory: &Path, json: bool) -> Result<()> {
        let cache = Cache::locate()?;
        match self {
            Self::Init => install(directory, &cache, json),
            Self::Clusters { k } => {
                let groups = clusters(directory, &cache, k)?;
                display(groups.as_slice(), json, summary)
            }
            Self::Watch => watch(Watcher::new(directory, &cache)?),
            Self::Query(query) => {
                let index = Index::open(directory, &cache)?;
                display(&query.run(&index)?, json, ToString::to_string)
            }
        }
    }
}

fn install(directory: &Path, cache: &Cache, json: bool) -> Result<()> {
    let root = Index::init(directory, cache)?.root().to_owned();
    let added = toolbox::search::refresh(&root, Some(model(cache)?.as_ref()))?;
    let message = if json {
        json!({"root": root, "new_knowledge_vectors": added}).to_string()
    } else {
        format!("{} is indexed", root.display())
    };
    io::line(&mut stdout(), &message)?;
    Ok(())
}

fn clusters(directory: &Path, cache: &Cache, k: NonZeroUsize) -> Result<Vec<Cluster>> {
    let root = workflow::root(directory)?;
    ensure!(root.join(store::local::PROJECT).try_exists()?, missing_index());
    let encoder = model(cache)?;
    let root = Index::open(directory, cache)?.root().to_owned();
    toolbox::search::refresh(&root, Some(encoder.as_ref()))?;
    drop(encoder);
    project_clusters(&root, k.get())
}

fn watch(watcher: Watcher) -> Result<()> {
    let ready = format!("{} is watched", watcher.root().display());
    if !io::line(&mut stdout(), &ready)? {
        return Ok(());
    }
    watcher.run(|| Ok(io::line(&mut stdout(), "the code changed, and is indexed")?))
}

fn display<T: Serialize + ?Sized>(value: &T, json: bool, render: fn(&T) -> String) -> Result<()> {
    let answer =
        if json { serde_json::to_string_pretty(value)? } else { io::terminal_text(&render(value)) };
    io::line(&mut stdout(), &answer)?;
    Ok(())
}

fn missing_index() -> error::Error {
    error::Error::failed_precondition(
        "Run `stopslop search init` to install the model and index this project.",
    )
}

fn model(cache: &Cache) -> Result<Arc<dyn store::Encoder + Send + Sync>> {
    Embeddings::new().cached(cache)?.with_context(missing_index)
}

fn summary(groups: &[Cluster]) -> String {
    if groups.is_empty() {
        return "No embedded texts.".into();
    }
    groups.iter().filter_map(representative).join("\n")
}

fn representative(group: &Cluster) -> Option<String> {
    let first = group.members.first()?;
    let label = first.sources.first().map_or_else(String::new, location);
    let mut text =
        Itertools::intersperse(first.content.split_whitespace(), " ").flat_map(str::chars);
    let excerpt: String = text.by_ref().take(80).collect();
    let more = if text.next().is_some() { "…" } else { "" };
    let excerpt = excerpt.trim_end();
    Some(format!("{}  size={}  {label}  {excerpt}{more}", group.id, group.size))
}

fn location(source: &Value) -> String {
    let field = |key: &str| source[key].as_str().unwrap_or_default();
    match field("kind") {
        "catalog" => format!("{} {}", field("catalog_kind"), field("id")),
        "document" => format!("document {}", field("id")),
        "annotation" => format!("annotation {} at {}", field("id"), field("path")),
        _ => format!("{}:{}", field("path"), source["start"]),
    }
}
