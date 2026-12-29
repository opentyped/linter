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
    Context, Finding, Line, Path, Refusal, Repository, Verdict, code::Shape, declaration::Kind,
};

/// The lines of one function, each with its number.
#[derive(Clone)]
struct Body {
    path: Path,
    name: String,
    lines: Vec<(Line, String)>,
}

impl Body {
    /// That it has the `length` lines from `at` that `other` has too.
    fn tell(&self, at: usize, length: usize, other: &Self) -> Finding {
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
    let bodies = area.sources.iter().map(|path| bodies(repository, path));
    let bodies: Vec<Body> = bodies.collect::<Result<Vec<_>, Refusal>>()?.concat();
    let mut seen: BTreeMap<Vec<&str>, Vec<Start>> = BTreeMap::new();
    let mut found = Vec::new();
    for (own, body) in bodies.iter().enumerate() {
        let mut told = 0;
        for at in 0..(body.lines.len() + 1).saturating_sub(least) {
            let run = body.lines[at..at + least].iter().map(|(_, text)| text.as_str()).collect();
            let starts = seen.entry(run).or_default();
            let apart = starts.iter().filter(|start| start.0 != own || start.1 + least <= at);
            let copies = apart
                .map(|(of, start)| (same(&bodies[*of].lines[*start..], &body.lines[at..]), *of));
            let longest = copies.max_by_key(|(length, _)| *length).filter(|_| at >= told);
            if let Some((length, other)) = longest {
                found.push(body.tell(at, length, &bodies[other]));
                told = at + length;
            }
            starts.push((own, at));
        }
    }
    Ok(found)
}

/// How many lines `one` and `other` start with that are the same.
fn same(one: &[(Line, String)], other: &[(Line, String)]) -> usize {
    one.iter().zip(other).take_while(|(one, other)| one.1 == other.1).count()
}

/// The functions in the file at `path` that are in no other.
fn bodies(repository: &Repository, path: &Path) -> Result<Vec<Body>, Refusal> {
    let text = repository.file(path).text()?.unwrap_or_default();
    let comments =
        repository.code(path).pieces().into_iter().filter(|it| it.shape == Shape::Comment);
    // One that starts after code leaves that code where it is.
    let comments: BTreeSet<Line> = comments
        .filter(|it| {
            let line = text.lines().nth(it.line.index()).unwrap_or_default();
            it.text.lines().next().is_some_and(|first| line.trim_start().starts_with(first))
        })
        .flat_map(|it| (u32::from(it.line)..=u32::from(it.last)).map(Line::from))
        .collect();
    let mut end = None;
    let mut bodies = Vec::new();
    for declaration in repository.code(path).declarations() {
        let called = matches!(declaration.symbol.kind, Kind::Function | Kind::Method | Kind::Macro);
        if !called || end.is_some_and(|end| declaration.span.first < end) {
            continue;
        }
        end = Some(declaration.span.end());
        let lines = (1..).map(Line::from).zip(text.lines()).skip(declaration.span.first.index());
        let lines = lines.take(declaration.span.lines as usize);
        let lines = lines.map(|(at, line)| (at, line.trim().to_owned()));
        let lines = lines.filter(|(at, line)| !line.is_empty() && !comments.contains(at));
        let name = declaration.symbol.name;
        bodies.push(Body { path: path.clone(), name, lines: lines.collect() });
    }
    Ok(bodies)
}

sdk::rule!(check);
