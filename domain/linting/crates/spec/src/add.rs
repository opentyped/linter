use crate::{
    document::{Document, Node},
    mistake::Mistake,
    module::Module,
};

/// What becomes of a spec a module is named in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    /// It names it already, by a line of its word with exactly its texts.
    Already,
    /// The spec's text, with the line that names it.
    Now(String),
}

/// `text`, a spec, with `module` named in it: after the last line of the first of its anchors there is, else first.
/// All else stays as it was, to the byte. It needs only KDL: what uses the module may be there before it.
///
/// # Errors
///
/// When `text` is no KDL, or the line, once written, is not read as one there.
pub fn add(text: &str, module: Module) -> Result<Added, Mistake> {
    let document = Document::read(text)?;
    let names = |node: &Node| {
        let texts = node.setting(&|_| false).ok().and_then(|setting| setting.texts().ok());
        node.keyword() == Some(module.keyword())
            && texts.is_some_and(|texts| texts == module.texts())
    };
    if document.nodes().iter().any(names) {
        return Ok(Added::Already);
    }
    let anchor = module.anchors().iter().find_map(|keyword| document.last(*keyword));
    let (more, line) = document.with_node(&module.to_string(), anchor);
    match Document::read(&more) {
        Ok(read) if read.nodes().iter().any(names) => Ok(Added::Now(more)),
        _ => Err(Mistake::new(
            line,
            format!("no place for `{module}`: write it where modules are named"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{Added, add};
    use crate::{Module, Spec};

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

    /// The text `module` is named in, in `text`.
    fn added(text: &str, module: Module) -> anyhow::Result<String> {
        match add(text, module)? {
            Added::Now(more) => Ok(more),
            Added::Already => anyhow::bail!("named already: {text}"),
        }
    }

    #[test]
    fn is_named_wherever_there_is_place() -> anyhow::Result<()> {
        let uses = Module::Rule { name: "uses", address: "https://x.y/uses.wasm" };
        for text in SPECS {
            let more = added(text, uses)?;
            let (before, after) =
                (text.parse::<Spec>()?.finished()?, more.parse::<Spec>()?.finished()?);
            assert_eq!(after.rules().len(), before.rules().len() + 1, "{more}");
            assert_eq!(after.checks().len(), before.checks().len(), "{more}");
            assert_eq!(
                after.rules().last().map(|rule| rule.name().as_str()),
                Some("uses"),
                "{more}"
            );
            assert_eq!(add(&more, uses)?, Added::Already, "{more}");
        }
        Ok(())
    }

    #[test]
    fn any_text_is_named_as_it_is() -> anyhow::Result<()> {
        let more = added("", Module::Rule { name: "a\0b", address: "\"x\".wasm" })?;
        let spec = more.parse::<Spec>()?;
        let rule = spec.rules().last().map(|rule| (rule.name().as_str(), rule.address().as_str()));
        assert_eq!(rule, Some(("a\0b", "\"x\".wasm")), "{more}");
        Ok(())
    }

    #[test]
    fn comments_stay_where_they_are() -> anyhow::Result<()> {
        let more = added("language \"a.toml\" // why\nx\n", Module::Language("b.toml"))?;
        assert_eq!(more, "language \"a.toml\" // why\nlanguage \"b.toml\"\nx\n");
        Ok(())
    }
}
