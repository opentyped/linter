//! `documented`: require a short opening comment in each source file matching a path pattern.
//!
//! ```kdl
//! documented "packages/*/src/lib.rs" "apps/*/main.py" max=20
//! ```
//!
//! Describe the file’s purpose before imports, declarations or other code. File attributes may come
//! first, and a Python module docstring counts. The first uninterrupted comment block must fit in
//! `max` lines. Each pattern must match at least one non-test source file.

use sdk::{Context, Filter, Finding, Path, Repository, Verdict, code::Shape};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let globs = setting.texts()?;
    let max: u32 = setting.property("max")?;
    let hint: Option<String> = setting.property("hint")?;
    if globs.is_empty() {
        return Err("`documented` takes the files that say what something is".into());
    }
    let filter = Filter::from(Some(globs.join("|")));
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let wrong = match said(repository, path) {
            0 => "does not start with what it is for".to_owned(),
            lines if lines > max => format!("says what it is in {lines} lines, more than {max}"),
            _ => continue,
        };
        found.push(Finding::at(path, None, wrong).hinted(hint.clone()));
    }
    Ok(found)
}

/// How many lines of comment `file` starts with: none when there is code before them.
fn said(repository: &Repository, path: &Path) -> u32 {
    let pieces = repository.code(path).pieces();
    let comments = || pieces.iter().filter(|piece| piece.shape == Shape::Comment);
    let Some(start) = comments().next().map(|first| first.line) else { return 0 };
    // A file is a declaration too, and starts where it starts.
    let declared = repository.code(path).declarations().into_iter().skip(1);
    let declared = declared.map(|one| one.span.first);
    let named = repository
        .code(path)
        .references()
        .into_iter()
        .filter(|one| one.imported)
        .map(|one| one.line);
    let lines = pieces.iter().filter(|it| it.shape != Shape::Comment && !it.attribute);
    let lines = lines.map(|it| it.line);
    if declared.chain(named).chain(lines).any(|line| line < start) {
        return 0;
    }
    // Each line of it may be a comment of its own.
    let end = comments()
        .fold(start, |end, it| if it.line <= end.next() { end.max(it.last) } else { end });
    u32::from(end) - u32::from(start) + 1
}

sdk::rule!(check);
