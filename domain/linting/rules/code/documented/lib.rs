//! `documented`: a file that stands for a package starts with a comment that says what that is, in
//! a few lines: more is not read.
//!
//! ```kdl
//! documented "packages/*/src/lib.rs" "apps/*/main.py" max=20
//! ```
//!
//! It comes before all code, attributes of the file aside, and in Python it may be a docstring.

use sdk::{Config, File, Filter, Finding, Place, Project, Selection, Shape, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let globs = config.words()?;
    let max: u32 = config.prop("max")?;
    let hint: Option<String> = config.prop("hint")?;
    if globs.is_empty() {
        return Err("`documented` takes the files that say what something is".into());
    }
    let Selection { paths, findings: mut found } =
        Filter::from(Some(globs.join("|"))).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        let wrong = match said(project, file) {
            0 => "does not start with what it is for".to_owned(),
            lines if lines > max => format!("says what it is in {lines} lines, more than {max}"),
            _ => continue,
        };
        found.push(Finding::at(file.path, None, wrong).hinted(hint.clone()));
    }
    Ok(found)
}

/// How many lines of comment `file` starts with: none when there is code before them.
fn said(project: &Project, file: File) -> u32 {
    let nodes = project.code(file.path).nodes();
    let comments = || nodes.iter().filter(|node| node.shape == Shape::Comment);
    let Some(start) = comments().next().map(|first| u32::from(first.line)) else { return 0 };
    // A file is a declaration too, and starts where it starts.
    let declared = project.code(file.path).declarations().into_iter().skip(1);
    let declared = declared.map(|one| u32::from(one.span.first));
    let named = project
        .code(file.path)
        .references()
        .into_iter()
        .filter(|one| one.imported)
        .map(|one| u32::from(one.line));
    let code = nodes.iter().filter(|it| it.shape != Shape::Comment && !it.attribute);
    let code = code.map(|it| u32::from(it.line));
    if declared.chain(named).chain(code).any(|line| line < start) {
        return 0;
    }
    // Each line of it may be a comment of its own.
    let end = comments().fold(start, |end, it| {
        let (line, last) = (u32::from(it.line), u32::from(it.last));
        if line <= end + 1 { end.max(last) } else { end }
    });
    end - start + 1
}

sdk::rule!(check);
