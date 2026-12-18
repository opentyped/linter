use std::str::FromStr;

use sdk::Refusal;
use serde::{Deserialize, Deserializer, de};
use text::Case;

/// A glob over names that may speak of the file or the declaration around it:
/// `{file}`, `{name.pascal}s`.
#[derive(Clone, Debug)]
pub(crate) struct Pattern {
    text: String,
    parts: Vec<Part>,
}

#[derive(Clone, Debug)]
enum Part {
    Text(String),
    File(Option<Case>),
    Name(Option<Case>),
}

impl FromStr for Pattern {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Refusal> {
        let (mut parts, mut rest) = (Vec::new(), text);
        while let Some((before, after)) = rest.split_once('{') {
            let (inside, after) =
                after.split_once('}').ok_or_else(|| format!("`{text}`: `{{` is not closed"))?;
            let (what, case) = match inside.split_once('.') {
                Some((what, case)) => {
                    (what, Some(case.parse::<Case>().map_err(|it| it.to_string())?))
                }
                None => (inside, None),
            };
            parts.push(Part::Text(before.to_owned()));
            parts.push(match what {
                "file" => Part::File(case),
                "name" => Part::Name(case),
                _ => {
                    return Err(format!(
                        "`{text}`: `{{{what}}}` is neither `{{file}}` nor `{{name}}`"
                    )
                    .into());
                }
            });
            rest = after;
        }
        parts.push(Part::Text(rest.to_owned()));
        Ok(Self { text: text.to_owned(), parts })
    }
}

/// It as it is written: `"{name.pascal}s"`.
impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?.parse().map_err(de::Error::custom)
    }
}

impl Pattern {
    /// Itself, for the file called `file` and the declaration called `name` in it.
    pub(crate) fn fill(&self, file: &str, name: &str) -> String {
        let written = |text: &str, case: &Option<Case>| match case {
            Some(case) => case.write(text),
            None => text.to_owned(),
        };
        let part = |part: &Part| match part {
            Part::Text(text) => text.clone(),
            Part::File(case) => written(file, case),
            Part::Name(case) => written(name, case),
        };
        self.parts.iter().map(part).collect()
    }

    /// Whether it says the same everywhere.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}
