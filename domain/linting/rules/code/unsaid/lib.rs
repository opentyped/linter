//! `unsaid`: words that are in no text and no comment here: what this code has no business
//! knowing. An import shows what code uses; this shows what it only knows of.
//!
//! ```kdl
//! unsaid "npm" "go.mod" path="sdk/*" hint="a language's file says it"
//! ```
//!
//! Of a file in no language of the spec, it is all there is. A word counts by itself: `npm` is in `run npm ci`, and not in `npmrc`.

use std::collections::BTreeSet;

use sdk::{Config, Project, Result, Shape};

fn check(config: &Config, project: &Project) -> Result {
    let words = config.words()?;
    let path: Option<String> = config.prop("path")?;
    let hint: Option<String> = config.prop("hint")?;
    if words.is_empty() {
        return Err("`unsaid` takes the words that are not said".to_owned());
    }
    let (files, mut found) = sdk::inside(&project.files, path.as_deref());
    for path in files {
        let mut said = BTreeSet::new();
        for (line, text) in texts(project, path)? {
            said.extend(words.iter().filter(|it| word::says(&text, it)).map(|it| (line, it)));
        }
        found.extend(said.into_iter().map(|(line, word)| {
            let message = format!("speaks of `{word}`");
            sdk::finding(path, line, message).hinted(hint.clone())
        }));
    }
    Ok(found)
}

/// Each text in the file at `path` and its line: what code says and writes beside itself, test
/// code left out; every line of what is no code.
fn texts(project: &Project, path: &str) -> Result<Vec<(u32, String)>> {
    if !project.is_known(path) {
        let text = project.text(path)?.unwrap_or_default();
        return Ok((1..).zip(text.lines().map(str::to_owned)).collect());
    }
    let code = sdk::code::tree(path).into_iter();
    let code = code.filter(|it| matches!(it.shape, Shape::Literal | Shape::Comment));
    Ok(code.map(|it| (it.line, it.text)).collect())
}

sdk::rule!(check);
