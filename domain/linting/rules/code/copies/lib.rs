//! `copies`: find repeated blocks of code within or across functions, methods and macros.
//!
//! ```kdl
//! copies lines=8
//! ```
//!
//! Set `lines` to the minimum number of consecutive matching lines, at least 2. The check skips
//! tests, blank lines and lines that start with a comment. It trims leading and trailing whitespace
//! but keeps inline comments and spacing within a line. Extract the repeated code into a shared
//! function.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{
    Context, Finding, Line, Path, Refusal, Repository, Verdict,
    code::{Pieces, Shape},
    declaration::Kind,
};

/// The lines of one function, each with its number.
struct Body {
    path: Path,
    name: String,
    lines: Vec<(Line, String)>,
}

impl Body {
    /// Report a repeated block at its first physical line.
    fn duplicate(&self, at: usize, length: usize, other: &Self) -> Finding {
        let message = format!("has the same {length} lines as `{}` in {}", other.name, other.path);
        let found = Finding::at(&self.path, self.lines[at].0, message);
        found.hint("have it once, and use it in both")
    }
}

/// A body, and a place in it.
type Start = (usize, usize);

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let least: usize = setting.property("lines")?;
    if least < 2 {
        return Err("`copies` takes how many lines are a copy: 2 or more".into());
    }
    let mut bodies = Vec::new();
    for path in &area.sources {
        bodies.extend(file_bodies(repository, path)?);
    }
    let mut seen: BTreeMap<Vec<&str>, Vec<Start>> = BTreeMap::new();
    let mut found = Vec::new();
    for (own, body) in bodies.iter().enumerate() {
        let mut covered_until = 0;
        for (at, window) in body.lines.windows(least).enumerate() {
            let run = window.iter().map(|(_, text)| text.as_str()).collect();
            let starts = seen.entry(run).or_default();
            let eligible =
                starts.iter().copied().filter(|&(of, start)| of != own || start + least <= at);
            if at >= covered_until
                && let Some((length, other)) = longest_match(&bodies, eligible, &body.lines[at..])
            {
                found.push(body.duplicate(at, length, &bodies[other]));
                covered_until = at + length;
            }
            // A covered line can still be the source of a later, longer match.
            starts.push((own, at));
        }
    }
    Ok(found)
}

/// Return the length and source body, preferring the latest of equally long matches.
fn longest_match(
    bodies: &[Body],
    starts: impl Iterator<Item = Start>,
    lines: &[(Line, String)],
) -> Option<(usize, usize)> {
    starts
        .map(|(of, start)| {
            let other = &bodies[of].lines[start..];
            let length = lines.iter().zip(other).take_while(|(a, b)| a.1 == b.1).count();
            (length, of)
        })
        .max_by_key(|(length, _)| *length)
}

/// Visit comments in source order. Keep lines where code precedes the comment.
fn comment_lines(text: &str, pieces: Pieces) -> BTreeSet<Line> {
    let mut lines = (1..).map(Line::from).zip(text.lines()).peekable();
    let mut comments = BTreeSet::new();
    for comment in pieces.into_iter().filter(|it| it.shape == Shape::Comment) {
        while lines.peek().is_some_and(|(at, _)| *at < comment.line) {
            lines.next();
        }
        let line = lines.peek().map_or("", |&(_, text)| text);
        if comment.text.lines().next().is_some_and(|first| line.trim_start().starts_with(first)) {
            comments.extend((u32::from(comment.line)..=u32::from(comment.last)).map(Line::from));
        }
    }
    comments
}

/// Collect the outermost routines, retaining source positions for diagnostics.
fn file_bodies(repository: &Repository, path: &Path) -> Result<Vec<Body>, Refusal> {
    let text = repository.file(path).text()?.unwrap_or_default();
    let comments = comment_lines(&text, repository.code(path).pieces());
    let mut source = (1..).map(Line::from).zip(text.lines());
    let mut end = None;
    let mut bodies = Vec::new();
    for declaration in repository.code(path).declarations() {
        let called = matches!(declaration.symbol.kind, Kind::Function | Kind::Method | Kind::Macro);
        if !called || end.is_some_and(|end| declaration.span.first < end) {
            continue;
        }
        end = Some(declaration.span.end());
        let lines = source
            .by_ref()
            .skip_while(|(at, _)| *at < declaration.span.first)
            .take(declaration.span.lines as usize)
            .map(|(at, line)| (at, line.trim()))
            .filter(|(at, line)| !line.is_empty() && !comments.contains(at))
            .map(|(at, line)| (at, line.to_owned()))
            .collect();
        let name = declaration.symbol.name;
        bodies.push(Body { path: path.clone(), name, lines });
    }
    Ok(bodies)
}

sdk::rule!(check);
