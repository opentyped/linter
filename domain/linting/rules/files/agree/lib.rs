//! `agree`: what several files say, as a version, is the same in all of them.
//!
//! ```kdl
//! agree hint="a release is made of all of them" {
//!     in "Cargo.toml" "[package]\nname = \"app\"\nversion = \"{}\""
//!     in "README.md" "app@v{}" "tag = \"v{}\""
//! }
//! ```
//!
//! `{}` is what has to be the same: letters, digits, `.`, `-`, `_` and `+`, the last of them a
//! letter or a digit. What is around it is as it is in the file, and is looked for everywhere in
//! it: a place that only starts the same is another one. A text that is nowhere is a finding too.

use sdk::{Finding, Line, Path, Place, Programs, Refusal, Repository, Setting, Verdict};

/// What is said somewhere.
struct Said {
    path: Path,
    line: Line,
    value: String,
}

fn check(setting: &Setting, _: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let hint = setting.property::<Option<String>>("hint")?;
    let (mut all, mut found) = (Vec::new(), Vec::new());
    for inner in setting.inside() {
        let words = inner.texts()?;
        let (path, patterns) = match words.as_slice() {
            [path, patterns @ ..] if inner.name() == "in" && !patterns.is_empty() => {
                (path, patterns)
            }
            _ => return Err("`agree` takes `in \"<file>\" \"<text with {}>\"…`".into()),
        };
        let path = Path::from(path.as_str());
        let file = repository.file(&path);
        let text = if file.exists { file.text()? } else { None };
        let Some(text) = text else {
            found.push(Finding::unmatched(path.text()));
            continue;
        };
        for pattern in patterns {
            let said = said(&path, &text, pattern)?;
            if said.is_empty() {
                let message = format!("says nothing as `{}`", pattern.escape_debug());
                found.push(Finding::at(&path, None, message).hinted(hint.clone()));
            }
            all.extend(said);
        }
    }
    let Some((first, others)) = all.split_first().filter(|(_, others)| !others.is_empty()) else {
        // What is nowhere is told of; but alone, it would agree with whatever it says.
        let alone = "`agree` takes two places or more, or it has nothing that could differ";
        return if found.is_empty() { Err(alone.into()) } else { Ok(found) };
    };
    for Said { path, line, value } in others.iter().filter(|one| one.value != first.value) {
        let message = format!("says `{value}`, and {} says `{}`", first.path, first.value);
        found.push(Finding::at(path, *line, message).hinted(hint.clone()));
    }
    Ok(found)
}

/// Everything that is in the place of `{}` where `text`, that of `path`, is as `pattern`.
fn said(path: &Path, text: &str, pattern: &str) -> Result<Vec<Said>, Refusal> {
    let (before, after) = pattern
        .split_once("{}")
        .filter(|(before, after)| !before.is_empty() && !after.contains("{}"))
        .ok_or_else(|| format!("`{pattern}` is not some text, and then one `{{}}`"))?;
    let one = |(at, _): (usize, &str)| {
        let start = at + before.len();
        let rest = &text[start..];
        let is = |letter: char| letter.is_alphanumeric() || ".-_+".contains(letter);
        let value = &rest[..rest.find(|letter| !is(letter)).unwrap_or(rest.len())];
        let value = value.trim_end_matches(|letter: char| !letter.is_alphanumeric());
        let whole = !value.is_empty() && rest[value.len()..].starts_with(after);
        let line = Line::from(text[..start].matches('\n').count() as u32 + 1);
        whole.then(|| Said { path: path.clone(), line, value: value.to_owned() })
    };
    Ok(text.match_indices(before).filter_map(one).collect())
}

sdk::rule!(check);
