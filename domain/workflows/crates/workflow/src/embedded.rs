//! Bundled and project definitions use the same parser and file names.
use crate::Definition;
use anyhow::{Context as _, Result};
use include_dir::{Dir, File, include_dir};
use std::collections::BTreeMap;

static SOURCE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../workflow");

pub(super) fn definitions() -> Result<Vec<Definition>> {
    let mut items = Vec::new();
    for (folder, kind) in [("skills", "skill"), ("tasks", "task"), ("workflows", "workflow")] {
        read_folder(folder, kind, &mut items)?;
    }
    Ok(items)
}

fn read_folder(folder: &str, kind: &str, items: &mut Vec<Definition>) -> Result<()> {
    let base = SOURCE.get_dir(folder).with_context(|| format!("missing {folder}"))?;
    let mut folders = vec![base];
    while let Some(dir) = folders.pop() {
        folders.extend(dir.dirs());
        for file in dir.files() {
            if let Some(item) = parse_file(folder, kind, file)? {
                items.push(item);
            }
        }
    }
    Ok(())
}

fn parse_file(folder: &str, kind: &str, file: &File<'_>) -> Result<Option<Definition>> {
    let path = file.path().strip_prefix(folder)?.to_str().context("invalid bundled path")?;
    let Some(id) = path.strip_suffix(".yml") else { return Ok(None) };
    let text = file.contents_utf8().context("invalid bundled text")?;
    let item =
        Definition::parse(kind, id, text).with_context(|| format!("invalid {folder}/{path}"))?;
    Ok(Some(item))
}

pub(super) fn aliases() -> Result<BTreeMap<String, String>> {
    let text = SOURCE
        .get_file("aliases.yml")
        .and_then(|file| file.contents_utf8())
        .context("missing skill aliases")?;
    Ok(serde_saphyr::from_str(text)?)
}
