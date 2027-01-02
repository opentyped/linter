//! Check citations against the verified checkout, one file at a time.
//! Source text can disprove a citation. Review still establishes semantic completeness.
use anyhow::{Context as _, Result};
use error::{Error, bail, ensure};
use std::{collections::BTreeMap, path::Path};
use store::annotations::{Scope, SourceRange};

pub(super) type Citations<'a> = BTreeMap<&'a str, Vec<(Span<'a>, &'a str)>>;

#[derive(Clone, Copy)]
pub(super) struct Span<'a> {
    pub(super) path: &'a str,
    pub(super) label: Option<&'a str>,
    first: u32,
    last: u32,
}

impl<'a> Span<'a> {
    pub(super) fn parse(value: &'a str) -> Result<Self> {
        let invalid = || Error::invalid_argument(format!("expected path:first-last, got {value}"));
        let (path, lines) = value.rsplit_once(':').with_context(invalid)?;
        let (lines, label) = match lines.split_once('#') {
            Some((lines, label)) if !label.is_empty() && label.trim() == label => {
                (lines, Some(label))
            }
            _ => (lines, None),
        };
        let (first, last) = lines.split_once('-').with_context(invalid)?;
        let first = first.parse::<u32>().ok().with_context(invalid)?;
        let last = last.parse::<u32>().ok().with_context(invalid)?;
        ensure!(first > 0 && first <= last && lines == format!("{first}-{last}"), invalid());
        Ok(Self { path, label, first, last })
    }

    pub(super) fn contains(self, inner: Self) -> bool {
        self.path == inner.path && self.first <= inner.first && inner.last <= self.last
    }

    pub(super) fn matches(self, range: &SourceRange) -> bool {
        range.scope == Scope::Lines
            && range.path == self.path
            && range.start_line == Some(self.first)
            && range.end_line == Some(self.last)
    }

    fn select<'b>(self, lines: &'b [&'b str]) -> Result<&'b [&'b str]> {
        let Self { path, first, last, .. } = self;
        let selected = lines.get(first as usize - 1..last as usize).with_context(|| {
            Error::invalid_argument(format!("signature beyond end of file: {path}:{first}-{last}"))
        })?;
        ensure!(
            selected.iter().any(|line| !line.trim().is_empty()),
            InvalidArgument,
            "empty source range {path}:{first}-{last}"
        );
        Ok(selected)
    }

    fn verify_name(
        self,
        lines: &[&str],
        symbol: &str,
        missing: &mut BTreeMap<u32, &str>,
    ) -> Result<()> {
        let selected = self.select(lines)?;
        let name = local_name(symbol);
        let mut tokens = selected.iter().flat_map(|line| text::names(line));
        let Self { path, first, last, .. } = self;
        ensure!(
            !name.chars().all(text::is_letter) || tokens.any(|(_, token)| token == name),
            InvalidArgument,
            "missing symbol {symbol} in {path}:{first}-{last}"
        );
        let mut definitions = missing.range(first..=last);
        if let Some((&line, _)) = definitions.find(|(_, found)| **found == name) {
            missing.remove(&line);
        }
        Ok(())
    }
}

fn read(dir: &Path, path: &str) -> Result<String> {
    let bytes = source::read_source(dir, path)?
        .with_context(|| Error::invalid_argument(format!("cannot read cited source {path}")))?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
}

pub(super) fn operations<'a>(dir: &Path, candidates: impl Iterator<Item = Span<'a>>) -> Result<()> {
    let mut files = BTreeMap::new();
    for span in candidates {
        files.entry(span.path).or_insert_with(Vec::new).push(span);
    }
    for (path, spans) in files {
        let source = read(dir, path)?;
        let lines: Vec<_> = source.lines().collect();
        for span in spans {
            span.select(&lines)?;
        }
    }
    Ok(())
}

pub(super) fn definitions(dir: &Path, files: &Citations<'_>, exclusions: &[&str]) -> Result<()> {
    for (&path, signatures) in files {
        let keyword =
            keyword(path).filter(|_| !exclusions.iter().any(|p| Path::new(path).starts_with(p)));
        if signatures.is_empty() && keyword.is_none() {
            continue;
        }
        let source = read(dir, path)?;
        let lines: Vec<_> = source.lines().collect();
        let mut missing = declarations(&lines, keyword);
        for &(span, symbol) in signatures {
            span.verify_name(&lines, symbol, &mut missing)?;
        }
        require_complete(path, &missing)?;
    }
    Ok(())
}

fn require_complete(path: &str, missing: &BTreeMap<u32, &str>) -> Result<()> {
    if let Some((line, name)) = missing.first_key_value() {
        bail!(InvalidArgument, "missing signature {name} at {path}:{line} or explicit exclusion");
    }
    Ok(())
}

// Operators and anonymous callbacks can have synthetic names without a source token.
fn local_name(symbol: &str) -> &str {
    let name = symbol.rsplit(['.', ':']).next().unwrap_or(symbol);
    name.split_once(['(', '<']).filter(|(id, _)| !id.is_empty()).map_or(name, |(id, _)| id)
}

fn keyword(path: &str) -> Option<&'static str> {
    match path.rsplit_once('.')?.1 {
        "rs" => Some("fn"),
        "py" | "pyi" | "scala" => Some("def"),
        "go" => Some("func"),
        "kt" | "kts" => Some("fun"),
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "php" | "sol" => Some("function"),
        _ => None,
    }
}

// Recognize only simple named declarations. Stop at possible multiline literals
// or block comments rather than treating embedded examples as definitions.
fn declarations<'a>(lines: &[&'a str], keyword: Option<&str>) -> BTreeMap<u32, &'a str> {
    let Some(keyword) = keyword else { return BTreeMap::new() };
    let ambiguous = ["/*", "\"\"\"", "'''", "r#\"", "`"];
    let plain =
        lines.iter().take_while(|line| !ambiguous.iter().any(|marker| line.contains(marker)));
    (1..)
        .zip(plain)
        .filter_map(|(n, line)| declaration(line, keyword).map(|name| (n, name)))
        .collect()
}

const MODIFIERS: &[&str] = &[
    "pub",
    "pub(crate)",
    "pub(super)",
    "const",
    "async",
    "unsafe",
    "export",
    "default",
    "public",
    "private",
    "protected",
    "static",
    "suspend",
];

fn declaration<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let mut words = line.split_whitespace().skip_while(|word| MODIFIERS.contains(word));
    let word = words.next()?;
    let (name, _) = words.next()?.split_once(['(', '<', '['])?;
    (word == keyword && !name.is_empty() && name.chars().all(text::is_letter)).then_some(name)
}
