//! `unsaid`: forbid specific terms in literals, comments and plain text.
//!
//! ```kdl
//! unsaid "npm" "go.mod" path="sdk/**" hint="a language's file says it"
//! ```
//!
//! Use `path` to select files. In recognized languages the check scans literals and comments
//! outside tests. In other text files it scans every line. Matching is case-sensitive. Letters,
//! digits and underscores cannot touch either end of a term, so `npm` matches `run npm ci` but
//! skips `npmrc` and `my_npm`.

use std::collections::BTreeSet;

use sdk::{Context, Filter, Finding, Line, Path, Refusal, Repository, Verdict, code::Shape};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let terms = setting.texts()?;
    let path: Option<String> = setting.property("path")?;
    let hint: Option<String> = setting.property("hint")?;
    if terms.is_empty() {
        return Err("`unsaid` takes the words that are not said".into());
    }
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.files);
    for path in filter.select(&area.files) {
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
