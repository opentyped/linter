use std::fmt;

use anyhow::{Result, ensure};
use kdl::KdlNode;

use crate::{document::Document, quoted::Quoted};

/// A module, as a spec names it.
#[derive(Clone, Copy, Debug)]
pub enum Named<'a> {
    /// A language's file, by its URL.
    Language(&'a str),
    /// A rule: what checks call it, and its URL.
    Rule(&'a str, &'a str),
}

impl fmt::Display for Named<'_> {
    /// Its line.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Language(url) => write!(f, "language {}", Quoted(url)),
            Self::Rule(name, url) => write!(f, "rule {} {}", Quoted(name), Quoted(url)),
        }
    }
}

impl Named<'_> {
    /// `text`, a spec, with this named in it, after the last of its kind; nothing when it is
    /// already. What uses it may be there before it: then the spec does not read yet.
    ///
    /// # Errors
    ///
    /// When `text` is not KDL.
    pub fn within(&self, text: &str) -> Result<Option<String>> {
        let read = Document::read(text)?;
        let before = read.kdl();
        if before.nodes().iter().any(|node| self.is(node)) {
            return Ok(None);
        }
        let last = |word| before.nodes().iter().rfind(|node| node.name().value() == word);
        let last = match self {
            Self::Language(_) => last("language"),
            Self::Rule(..) => last("rule").or_else(|| last("language")),
        };
        let more = match last.map(|node| end(text, node)) {
            Some(end) => format!("{}\n{self}{}", &text[..end], &text[end..]),
            None => format!("{self}\n{text}"),
        };
        let found = Document::read(&more)?.kdl().nodes().iter().any(|node| self.is(node));
        ensure!(found, "arch.spec has no place for `{self}`: write it where modules are named");
        Ok(Some(more))
    }

    /// Whether `node` says the same.
    fn is(&self, node: &KdlNode) -> bool {
        let said = node.entries().iter().filter(|entry| entry.name().is_none());
        let said: Vec<_> = said.map(|entry| entry.value().as_string()).collect();
        match self {
            Self::Language(url) => node.name().value() == "language" && said == [Some(*url)],
            Self::Rule(name, url) => {
                node.name().value() == "rule" && said == [Some(*name), Some(*url)]
            }
        }
    }
}

/// Where something can come after `node`: the end of its line, when only a comment is left there.
fn end(text: &str, node: &KdlNode) -> usize {
    let span = node.span();
    let all = &text[..span.offset() + span.len()];
    let end = all.trim_end().len();
    let rest = text[end..].lines().next().unwrap_or_default();
    let comment = rest.trim().is_empty() || rest.trim_start().starts_with("//");
    if comment { end + rest.len() } else { end }
}

#[cfg(test)]
mod tests {
    use super::Named;
    use crate::{Draft, Spec};

    /// Each a spec in which `uses` is not named yet, however it looks.
    const SPECS: [&str; 9] = [
        "",
        "language \"a.toml\" // why\n",
        "rule \"a\" \"a.wasm\" // why\na\n",
        "rule \"a\" \"a.wasm\"\n/*\nrule \"b\" \"b.wasm\"\n*/\na\n",
        "rule \"a\" \"a.wasm\"\n// rule \"uses\" \"https://x.y/uses.wasm\"\na\n",
        "rule \"a\" \"a.wasm\"\n/- rule \"uses\" \"https://x.y/uses.wasm\"\na\n",
        "// }\nrule \"a\" \"a.wasm\" {\n    run \"b\"\n}\na\n",
        "rule \"a\" \\\n    \"a.wasm\"\na\n",
        "rule \"a\" \"a.wasm\"; a\nlayer \"l\" \"l\" { a }",
    ];

    #[test]
    fn is_named_wherever_there_is_place() -> anyhow::Result<()> {
        let uses = Named::Rule("uses", "https://x.y/uses.wasm");
        for text in SPECS {
            let more = uses.within(text)?.unwrap_or_default();
            let (before, after) = (text.parse::<Spec>()?, more.parse::<Spec>()?);
            assert_eq!(after.rules().len(), before.rules().len() + 1, "{more}");
            assert_eq!(after.checks().len(), before.checks().len(), "{more}");
            assert_eq!(
                after.rules().last().map(|rule| rule.name().as_str()),
                Some("uses"),
                "{more}"
            );
            assert!(uses.within(&more)?.is_none(), "{more}");
        }
        Ok(())
    }

    #[test]
    fn any_text_is_named_as_it_is() -> anyhow::Result<()> {
        let more = Named::Rule("a\0b", "\"x\".wasm").within("")?.unwrap_or_default();
        let draft = more.parse::<Draft>()?;
        let rule =
            draft.rules().last().map(|rule| (rule.name().as_str(), rule.location().as_str()));
        assert_eq!(rule, Some(("a\0b", "\"x\".wasm")), "{more}");
        Ok(())
    }

    #[test]
    fn comments_stay_where_they_are() -> anyhow::Result<()> {
        let more = Named::Language("b.toml").within("language \"a.toml\" // why\nx\n")?;
        assert_eq!(more.as_deref(), Some("language \"a.toml\" // why\nlanguage \"b.toml\"\nx\n"));
        Ok(())
    }
}
