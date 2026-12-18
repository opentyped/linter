//! `unsaid`: words that are in no text and no comment here: what this code has no business
//! knowing. An import shows what code uses; this shows what it only knows of.
//!
//! ```kdl
//! unsaid "npm" "go.mod" path="sdk/**" hint="a language's file says it"
//! ```
//!
//! Of a file in no language of the spec, it is all there is. A word counts by itself: `npm` is in `run npm ci`, and not in `npmrc`.

use std::collections::BTreeSet;

use sdk::{
    Config, File, Filter, Finding, Line, Place, Project, Refusal, Selection, Shape, Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let words = config.words()?;
    let path: Option<String> = config.prop("path")?;
    let hint: Option<String> = config.prop("hint")?;
    if words.is_empty() {
        return Err("`unsaid` takes the words that are not said".into());
    }
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.files);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        let mut said = BTreeSet::new();
        for (line, text) in texts(project, file)? {
            said.extend(words.iter().filter(|it| word::says(&text, it)).map(|it| (line, it)));
        }
        found.extend(said.into_iter().map(|(line, word)| {
            let message = format!("speaks of `{word}`");
            Finding::at(file.path, line, message).hinted(hint.clone())
        }));
    }
    Ok(found)
}

/// Each text in `file` and its line: what code says and writes beside itself, test
/// code left out; every line of what is no code.
fn texts(project: &Project, file: File) -> Result<Vec<(Line, String)>, Refusal> {
    if !file.is_code() {
        let text = file.text()?.unwrap_or_default();
        return Ok((1..).map(Line::from).zip(text.lines().map(str::to_owned)).collect());
    }
    let code = project.code(file.path).nodes().into_iter();
    let code = code.filter(|it| matches!(it.shape, Shape::Literal | Shape::Comment));
    Ok(code.map(|it| (it.line, it.text)).collect())
}

sdk::rule!(check);
