//! Code without what is inside of it: every declaration as it is named, taken and returned, the
//! same in every language.

use lang::{Kind, Node, Param};

use crate::{File, Graph};

/// Code in signatures.
pub struct Outline<'a>(pub &'a Graph);

impl Outline<'_> {
    /// What `file` declares, each on a line after its own, what is in it further in; nothing when
    /// that is nothing. Test code is left out, and what is not `public` when only that is asked.
    #[must_use]
    pub fn outline(&self, file: &File, public: bool) -> Option<String> {
        let lines = self.outlined(self.0.nodes_of(file).first()?, 1, public);
        if lines.is_empty() { None } else { Some(format!("{}\n{}\n", file.path, lines.join("\n"))) }
    }

    /// What `node` is in one line: its kind and name, what it takes and returns, and what is in it.
    #[must_use]
    pub fn says(&self, node: &Node) -> String {
        let nodes = self.0.nodes_of(&self.0.files[node.file as usize]);
        let parts = nodes.iter().filter(|part| part.parent == Some(node.id));
        let parts: Vec<String> = parts.filter(|part| is_part(part.kind)).map(Node::typed).collect();
        let seen = if node.public { "pub " } else { "" };
        format!("{seen}{}{}", node.says(), braced(&parts))
    }

    fn outlined(&self, around: &Node, depth: usize, public: bool) -> Vec<String> {
        let nodes = self.0.nodes_of(&self.0.files[around.file as usize]);
        let inside = nodes.iter().filter(|node| node.parent == Some(around.id) && !node.test);
        let mut lines = Vec::new();
        for node in inside.filter(|node| !is_part(node.kind)) {
            // What is in a function is for who reads that.
            let callable = matches!(node.kind, Kind::Function | Kind::Method);
            let within = if callable { Vec::new() } else { self.outlined(node, depth + 1, public) };
            // One that holds something public is shown for it.
            if public && !node.public && within.is_empty() {
                continue;
            }
            let (indent, line) = ("  ".repeat(depth), node.span.first);
            lines.push(format!("{indent}{line} {}", self.says(node)));
            lines.extend(within);
        }
        lines
    }
}

/// Whether a `kind` is said with what it is in, and not on a line of its own.
const fn is_part(kind: Kind) -> bool {
    matches!(kind, Kind::Field | Kind::EnumMember)
}

fn braced(parts: &[String]) -> String {
    if parts.is_empty() { String::new() } else { format!(" {{ {} }}", parts.join(", ")) }
}

/// A trait that says in one line what a declaration is.
trait Says {
    /// What it is, its name, what it takes and returns, and what it is by declaring it.
    fn says(&self) -> String;
    /// Its name, and its type when that is written.
    fn typed(&self) -> String;
}

impl Says for Node {
    fn says(&self) -> String {
        let signature = &self.signature;
        let callable = matches!(self.kind, Kind::Function | Kind::Method);
        let taken = if callable { taken(&signature.params) } else { String::new() };
        let returns = signature.kind.as_ref().map(|kind| format!(": {}", one_line(kind)));
        let is = signature.implements.iter().map(|name| one_line(name)).collect::<Vec<_>>();
        let is = if is.is_empty() { String::new() } else { format!(" is {}", is.join(", ")) };
        format!("{} {}{taken}{}{is}", self.kind, self.name, returns.unwrap_or_default())
    }

    fn typed(&self) -> String {
        let kind = self.signature.kind.as_ref();
        kind.map_or_else(|| self.name.clone(), |kind| format!("{}: {}", self.name, one_line(kind)))
    }
}

fn taken(params: &[Param]) -> String {
    let one = |param: &Param| match &param.kind {
        Some(kind) => format!("{}: {}", one_line(&param.name), one_line(kind)),
        None => one_line(&param.name),
    };
    format!("({})", params.iter().map(one).collect::<Vec<_>>().join(", "))
}

/// `text` as it is written, its lines and spaces made one.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
