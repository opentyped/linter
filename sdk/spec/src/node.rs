use contract::Config;
use kdl::{KdlNode, KdlValue};
use serde_json::{Map, Value};

/// `node` as a rule gets it, with those nodes inside it that `keep` keeps.
pub(crate) fn config(node: &KdlNode, keep: &dyn Fn(&str) -> bool) -> Config {
    let (mut args, mut props) = (Vec::new(), Map::new());
    for entry in node.entries() {
        let value = value(entry.value());
        match entry.name() {
            Some(name) => drop(props.insert(name.value().to_owned(), value)),
            None => args.push(value),
        }
    }
    let inside = node.iter_children().filter(|child| keep(child.name().value()));
    let inside = inside.map(|child| config(child, &|_| true)).collect();
    Config::new(node.name().value(), args, props, inside)
}

fn value(value: &KdlValue) -> Value {
    match value {
        KdlValue::String(text) => Value::from(text.as_str()),
        KdlValue::Integer(number) => i64::try_from(*number).map_or(Value::Null, Value::from),
        KdlValue::Float(number) => Value::from(*number),
        KdlValue::Bool(yes) => Value::from(*yes),
        KdlValue::Null => Value::Null,
    }
}
