use std::collections::BTreeMap;

use anyhow::Result;
use saphyr::{LoadableYamlNode as _, MarkedYaml, Scalar, YamlData};
use serde_json::value::RawValue;
use toml::de::{DeTable, DeValue};

/// What is said at one place of a file.
#[derive(Debug)]
pub enum Value {
    /// Text.
    Text(String),
    /// `true` or `false`.
    Flag(bool),
    /// Each key, its line and what it is.
    Table(Vec<(String, u32, Self)>),
    /// Each one's line, and it.
    List(Vec<(u32, Self)>),
    /// A number, a date, nothing.
    Other,
}

impl Value {
    /// What the TOML `text` says.
    ///
    /// # Errors
    ///
    /// When it is not TOML.
    pub fn toml(text: &str) -> Result<Self> {
        Ok(Self::of_table(&Lines::of(text), DeTable::parse(text)?.get_ref()))
    }

    fn of_table(lines: &Lines, table: &DeTable) -> Self {
        let one = |(key, value): (&toml::Spanned<std::borrow::Cow<str>>, _)| {
            let line = lines.at(key.span().start);
            (key.get_ref().clone().into_owned(), line, Self::of_toml(lines, value))
        };
        Self::Table(table.iter().map(one).collect())
    }

    fn of_toml(lines: &Lines, value: &toml::Spanned<DeValue>) -> Self {
        match value.get_ref() {
            DeValue::String(said) => Self::Text(said.clone().into_owned()),
            DeValue::Boolean(flag) => Self::Flag(*flag),
            DeValue::Table(table) => Self::of_table(lines, table),
            DeValue::Array(list) => {
                let one =
                    |one: &_| (lines.at(toml::Spanned::span(one).start), Self::of_toml(lines, one));
                Self::List(list.iter().map(one).collect())
            }
            _ => Self::Other,
        }
    }

    /// What the JSON `text` says.
    ///
    /// # Errors
    ///
    /// When it is not JSON.
    pub fn json(text: &str) -> Result<Self> {
        Self::of_json(&Lines::of(text), serde_json::from_str(text)?)
    }

    /// `raw` is a slice of the text: where it starts is where it is.
    fn of_json(lines: &Lines, raw: &RawValue) -> Result<Self> {
        let at =
            |raw: &RawValue| lines.at(raw.get().as_ptr() as usize - lines.text.as_ptr() as usize);
        let own = raw.get();
        Ok(match own.chars().next() {
            Some('"') => Self::Text(serde_json::from_str(own)?),
            Some('t') => Self::Flag(true),
            Some('f') => Self::Flag(false),
            Some('{') => {
                let table: BTreeMap<String, &RawValue> = serde_json::from_str(own)?;
                let one = |(key, raw): (String, &RawValue)| {
                    Ok((key, at(raw), Self::of_json(lines, raw)?))
                };
                Self::Table(table.into_iter().map(one).collect::<Result<_>>()?)
            }
            Some('[') => {
                let list: Vec<&RawValue> = serde_json::from_str(own)?;
                let one = |raw: &RawValue| Ok((at(raw), Self::of_json(lines, raw)?));
                Self::List(list.into_iter().map(one).collect::<Result<_>>()?)
            }
            _ => Self::Other,
        })
    }

    /// What the first document of the YAML `text` says.
    ///
    /// # Errors
    ///
    /// When it is not YAML.
    pub fn yaml(text: &str) -> Result<Self> {
        let first = MarkedYaml::load_from_str(text)?.into_iter().next();
        Ok(first.map_or(Self::Other, |first| Self::of_yaml(&first)))
    }

    fn of_yaml(value: &MarkedYaml) -> Self {
        let line = |value: &MarkedYaml| value.span.start.line() as u32;
        match &value.data {
            YamlData::Value(Scalar::String(text)) => Self::Text(text.clone().into_owned()),
            YamlData::Value(Scalar::Boolean(flag)) => Self::Flag(*flag),
            YamlData::Mapping(table) => {
                let one = |(key, value): (&MarkedYaml, &MarkedYaml)| match Self::of_yaml(key) {
                    Self::Text(name) => Some((name, line(key), Self::of_yaml(value))),
                    _ => None,
                };
                Self::Table(table.iter().filter_map(one).collect())
            }
            YamlData::Sequence(list) => {
                Self::List(list.iter().map(|one| (line(one), Self::of_yaml(one))).collect())
            }
            _ => Self::Other,
        }
    }

    /// Every value at `keys`, joined by `.`, in this one; `*` is every key.
    #[must_use]
    pub fn at(&self, keys: &str) -> Vec<&Self> {
        let Self::Table(table) = self else { return Vec::new() };
        let (key, rest) =
            keys.split_once('.').map_or((keys, None), |(key, rest)| (key, Some(rest)));
        let found = table.iter().filter(|(name, ..)| key == "*" || name == key);
        let found = found.map(|(.., value)| value);
        match rest {
            Some(rest) => found.flat_map(|value| value.at(rest)).collect(),
            None => found.collect(),
        }
    }

    /// The text at `keys`, when there is one.
    #[must_use]
    pub fn text_at(&self, keys: &str) -> Option<&str> {
        self.at(keys).into_iter().find_map(Self::text)
    }

    /// What the tables at `keys` have, in order: each key, its line and its value.
    pub fn rows(&self, keys: &str) -> impl Iterator<Item = (&str, u32, &Self)> {
        self.at(keys).into_iter().flat_map(Self::own)
    }

    /// The same of itself, when it is a table.
    pub fn own(&self) -> impl Iterator<Item = (&str, u32, &Self)> {
        let table = if let Self::Table(table) = self { table.as_slice() } else { &[] };
        table.iter().map(|(key, line, value)| (key.as_str(), *line, value))
    }

    /// What the lists at `keys` have, in order: each line and value.
    pub fn items(&self, keys: &str) -> impl Iterator<Item = (u32, &Self)> {
        let items = self.at(keys).into_iter().filter_map(|value| match value {
            Self::List(list) => Some(list),
            _ => None,
        });
        items.flatten().map(|(line, value)| (*line, value))
    }

    /// Each text in the lists at `keys`.
    pub fn texts(&self, keys: &str) -> impl Iterator<Item = String> {
        self.items(keys).filter_map(|(_, one)| Some(one.text()?.to_owned()))
    }

    /// The flag at `keys`, when there is one.
    #[must_use]
    pub fn flag_at(&self, keys: &str) -> Option<bool> {
        self.at(keys)
            .into_iter()
            .find_map(|value| if let Self::Flag(flag) = value { Some(*flag) } else { None })
    }

    /// It, when it is text.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        if let Self::Text(text) = self { Some(text) } else { None }
    }
}

/// A text, and where each of its lines starts.
struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn of(text: &'a str) -> Self {
        let ends = text.match_indices('\n').map(|(at, _)| at + 1);
        Self { text, starts: std::iter::once(0).chain(ends).collect() }
    }

    /// The line `offset` is on, from 1.
    fn at(&self, offset: usize) -> u32 {
        self.starts.partition_point(|start| *start <= offset) as u32
    }
}
