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
    Filter, Finding, Line, Path, Place, Programs, Refusal, Repository, Setting, Verdict,
    code::Shape,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let terms = setting.texts()?;
    let path: Option<String> = setting.property("path")?;
    let hint: Option<String> = setting.property("hint")?;
    if terms.is_empty() {
        return Err("`unsaid` takes the words that are not said".into());
    }
    let filter = Filter::from(path);
    let mut found = filter.faults(&place.files);
    for path in filter.select(&place.files) {
        let mut said = BTreeSet::new();
        for (line, written) in texts(repository, path)? {
            said.extend(terms.iter().filter(|it| text::says(&written, it)).map(|it| (line, it)));
        }
        found.extend(said.into_iter().map(|(line, term)| {
            let message = format!("speaks of `{term}`");
            Finding::at(path, line, message).hinted(hint.clone())
        }));
    }
    Ok(found)
}

/// Each text in `file` and its line: what code says and writes beside itself, test
/// code left out; every line of what is no code.
fn texts(repository: &Repository, path: &Path) -> Result<Vec<(Line, String)>, Refusal> {
    let file = repository.file(path);
    if !file.is_code {
        let text = file.text()?.unwrap_or_default();
        return Ok((1..).map(Line::from).zip(text.lines().map(str::to_owned)).collect());
    }
    let pieces = repository.code(path).pieces().into_iter();
    let said = pieces.filter(|it| matches!(it.shape, Shape::Literal | Shape::Comment));
    Ok(said.map(|it| (it.line, it.text)).collect())
}

sdk::rule!(check);
