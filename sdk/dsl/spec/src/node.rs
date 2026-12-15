use anyhow::{Context as _, Result, bail, ensure};
use config::Config;
use kdl::{KdlNode, KdlValue};
use serde_json::{Map, Value};

/// `node` as a rule gets it, with those nodes inside it that `keep` keeps.
///
/// # Errors
///
/// When it says something that would be read as nothing.
pub(crate) fn config(node: &KdlNode, keep: &dyn Fn(&str) -> bool) -> Result<Config> {
    let (mut args, mut props) = (Vec::new(), Map::new());
    let called = node.name().value();
    for entry in node.entries() {
        let value = value(entry.value()).with_context(|| format!("`{called}`"))?;
        let Some(name) = entry.name() else {
            args.push(value);
            continue;
        };
        let twice = props.insert(name.value().to_owned(), value).is_some();
        ensure!(!twice, "`{called}` says `{}=` twice", name.value());
    }
    let inside = node.iter_children().filter(|child| keep(child.name().value()));
    let inside = inside.map(|child| config(child, &|_| true)).collect::<Result<_>>()?;
    Ok(Config::new(called, args, props, inside))
}

fn value(value: &KdlValue) -> Result<Value> {
    Ok(match value {
        KdlValue::String(text) => Value::from(text.as_str()),
        KdlValue::Integer(number) => {
            Value::from(i64::try_from(*number).with_context(|| format!("{number} is too large"))?)
        }
        KdlValue::Float(number) => Value::from(*number),
        KdlValue::Bool(yes) => Value::from(*yes),
        KdlValue::Null => bail!("`#null` says nothing: leave it out"),
    })
}
