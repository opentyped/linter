//! What a package's manifest states, and on which line.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result};
use serde_json::value::RawValue;
use toml::{
    Spanned,
    de::{DeTable, DeValue},
};

use crate::definition::{Format, Package as Rules};

/// A dependency as a manifest lists it.
#[derive(Clone)]
pub(crate) struct Stated {
    /// What code calls it.
    pub(crate) name: String,
    /// What it is.
    pub(crate) package: String,
    pub(crate) line: u32,
}

/// What a manifest says.
#[derive(Default)]
pub(crate) struct Manifest {
    pub(crate) name: Option<String>,
    pub(crate) dependencies: Vec<Stated>,
    /// What only tests and tools use.
    pub(crate) development: Vec<Stated>,
    /// What packages refer to by name.
    pub(crate) shared: Vec<Stated>,
}

impl Stated {
    fn new(name: &str, line: u32) -> Self {
        Self { name: name.to_owned(), package: name.to_owned(), line }
    }
}

impl Manifest {
    pub(crate) fn read(rules: &Rules, text: &str) -> Result<Self> {
        match rules.format {
            Format::Toml => Self::toml(rules, text),
            Format::Json => Self::json(rules, text),
            Format::Go => Ok(Self::go(text)),
        }
    }

    fn toml(rules: &Rules, text: &str) -> Result<Self> {
        let table = DeTable::parse(text)?;
        let name = at(table.get_ref(), &rules.name);
        let name = name.first().and_then(|name| name.as_str()).map(str::to_owned);
        let list = |keys: &String| {
            let tables = at(table.get_ref(), keys).into_iter();
            tables.flat_map(|table| listed(rules, text, table)).collect::<Vec<_>>()
        };
        Ok(Self {
            name,
            dependencies: rules.tables.used.iter().flat_map(list).collect(),
            development: rules.tables.development.iter().flat_map(list).collect(),
            shared: rules.tables.shared.iter().flat_map(list).collect(),
        })
    }

    fn json(rules: &Rules, text: &str) -> Result<Self> {
        type Object<'a> = BTreeMap<&'a str, &'a RawValue>;
        let object: Object = serde_json::from_str(text)?;
        let name = object.get(rules.name.as_str());
        let name = name.map(|name| serde_json::from_str(name.get())).transpose()?;
        let list = |keys: &[String]| -> Result<Vec<Stated>> {
            let mut all = Vec::new();
            for table in keys.iter().filter_map(|key| object.get(key.as_str())) {
                let table: Object = serde_json::from_str(table.get()).context("dependencies")?;
                // Keys are slices of `text`: where they start is where they are.
                let offset = |key: &str| key.as_ptr() as usize - text.as_ptr() as usize;
                all.extend(table.keys().map(|key| Stated::new(key, line(text, offset(key)))));
            }
            Ok(all)
        };
        let dependencies = list(&rules.tables.used)?;
        let development = list(&rules.tables.development)?;
        Ok(Self { name, dependencies, development, shared: Vec::new() })
    }

    /// `go.mod`: `module <name>`, `require <name> <version>`, `require ( … )`. What is marked
    /// `// indirect` is a dependency of a dependency.
    fn go(text: &str) -> Self {
        let (mut manifest, mut within) = (Self::default(), false);
        let lines = text.lines().zip(1..).filter(|(line, _)| !line.ends_with("// indirect"));
        for (text, line) in lines {
            let mut words = text.split("//").next().unwrap_or_default().split_whitespace();
            match (words.next(), words.next()) {
                (Some(")"), _) => within = false,
                (Some(block), Some("(")) => within = block == "require",
                (Some(name), _) if within => manifest.dependencies.push(Stated::new(name, line)),
                (Some("module"), Some(name)) => manifest.name = Some(name.to_owned()),
                (Some("require"), Some(name)) => {
                    manifest.dependencies.push(Stated::new(name, line));
                }
                _ => {}
            }
        }
        manifest
    }
}

/// Every value at `keys`, joined by `.`, under `table`; `*` is every key.
fn at<'a, 't>(table: &'a DeTable<'t>, keys: &str) -> Vec<&'a DeValue<'t>> {
    let (key, rest) = keys.split_once('.').map_or((keys, None), |(key, rest)| (key, Some(rest)));
    let values = table.iter().filter(|(name, _)| key == "*" || name.get_ref() == key);
    let values = values.map(|(_, value)| value.get_ref());
    let Some(rest) = rest else { return values.collect() };
    values.filter_map(DeValue::as_table).flat_map(|table| at(table, rest)).collect()
}

/// The dependencies in `value`: a table's keys, or a list of requirements.
fn listed(rules: &Rules, text: &str, value: &DeValue) -> Vec<Stated> {
    let key = |(key, value): (&Spanned<_>, &Spanned<DeValue>)| {
        let name: &std::borrow::Cow<str> = key.get_ref();
        let own = rules.tables.renamed.as_ref().and_then(|own| value.get_ref().get(own.as_str()));
        let own = own.and_then(|own| own.get_ref().as_str()).unwrap_or(name);
        let line = line(text, key.span().start);
        Stated { package: own.to_owned(), ..Stated::new(name, line) }
    };
    let one = |one: &Spanned<DeValue>| {
        // `"requests>=2"`, as Python lists them.
        Stated::new(bare(one.get_ref().as_str().unwrap_or_default()), line(text, one.span().start))
    };
    match value {
        DeValue::Table(table) => table.iter().map(key).collect(),
        DeValue::Array(list) => list.iter().map(one).collect(),
        _ => Vec::new(),
    }
}

/// The name in a requirement: all before its extras, version or marker (PEP 508).
fn bare(text: &str) -> &str {
    let end = text.find(|letter: char| !(letter.is_ascii_alphanumeric() || "-_.".contains(letter)));
    &text[..end.unwrap_or(text.len())]
}

/// The line `offset` is on, from 1.
fn line(text: &str, offset: usize) -> u32 {
    text.as_bytes()[..offset].split(|byte| *byte == b'\n').count() as u32
}
