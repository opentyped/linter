use crate::{line::Line, mistake::Mistake, node::Node};

/// A runtime call declared by a top-level `connect` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    /// Project-relative path of the caller.
    pub from: String,
    /// Project-relative path of the callee.
    pub to: String,
    /// How the caller reaches the callee, for example `http` or `cli`.
    pub via: String,
    /// The declaration's line in the spec.
    pub line: Line,
}

impl Connection {
    /// Keep calls in source order. The same files may communicate in several ways.
    pub(crate) fn add(all: &mut Vec<Self>, node: Node) -> Result<(), Mistake> {
        let call = Self::read(node)?;
        let same =
            |other: &&Self| other.from == call.from && other.to == call.to && other.via == call.via;
        if let Some(first) = all.iter().find(same) {
            return Err(
                node.refuse(format!("duplicate `connect`, first declared at {}", first.line))
            );
        }
        all.push(call);
        Ok(())
    }

    fn read(node: Node) -> Result<Self, Mistake> {
        if node.kdl.ty().is_some() || node.kdl.children().is_some() {
            return Err(node.refuse("`connect` takes no type annotation or child block"));
        }
        node.read(|setting| {
            let texts = setting.texts().map_err(|it| node.refuse(it))?;
            let Ok([from, to]) = <[String; 2]>::try_from(texts) else {
                return Err(node.refuse(r#"`connect` takes "<from>" "<to>" via="<transport>""#));
            };
            endpoints(node, &from, &to)?;
            let via: String = setting.property("via").map_err(|it| node.refuse(it))?;
            if !transport(&via) {
                return Err(node.refuse("`via` must match `[a-z][a-z0-9_-]{0,31}`"));
            }
            Ok(Self { from, to, via, line: node.line() })
        })
    }
}

fn endpoints(node: Node, from: &str, to: &str) -> Result<(), Mistake> {
    for path in [from, to] {
        if !exact(path) {
            return Err(node.refuse(format!(
                "`connect` needs exact project-relative paths with `/` separators, got {path:?}"
            )));
        }
    }
    if from == to {
        return Err(node.refuse("`connect` needs two distinct paths"));
    }
    Ok(())
}

// Check the spelling before any platform-specific path handling can normalize it.
fn exact(path: &str) -> bool {
    !path.contains(['\\', ':', '*', '?', '[', ']', '{', '}'])
        && !path.contains(char::is_control)
        && path.split('/').all(|part| !part.trim().is_empty() && !matches!(part, "." | ".."))
}

fn transport(via: &str) -> bool {
    via.len() <= 32
        && via.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && via
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}
