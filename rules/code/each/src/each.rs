// linter:allow-file cycles -- an `each` expects things, and one of them is another `each`
use kit::{Config, Finding, Node, Result};

use crate::{
    expect::Expect,
    select::{Asked, Select},
};

/// What every declaration of a kind has to be.
pub(crate) struct Each {
    select: Select,
    expects: Vec<Expect>,
    /// What to do about it, in the spec's words.
    hint: Option<String>,
}

impl Each {
    pub(crate) fn read(config: &Config) -> Result<Self> {
        let (select, Asked { min, max, hint }) = Select::read(config)?;
        if min.or(max).is_some() {
            return Err("`each` looks at every one; `has` counts them".to_owned());
        }
        let expects = config.children().iter().map(Expect::read).collect::<Result<Vec<_>>>()?;
        if expects.is_empty() {
            return Err(format!("`{}` expects nothing of what it finds", config.name));
        }
        Ok(Self { select, expects, hint })
    }

    /// Checks `node`, when it is one of these, among the `nodes` of its file.
    pub(crate) fn check(&self, node: &Node, nodes: &[Node], found: &mut Vec<Finding>) {
        if !self.select.is(node, &nodes[0].name, None) {
            return;
        }
        for expect in &self.expects {
            if let Expect::Each(each) = expect {
                let inside = nodes.iter().filter(|inner| inner.parent == Some(node.id));
                inside.for_each(|inner| each.check(inner, nodes, found));
                continue;
            }
            found.extend(expect.fails(node, nodes).map(|message| Finding {
                hint: expect.hint().or(self.hint.as_ref()).cloned(),
                ..kit::finding(&node.path, node.line, message)
            }));
        }
    }
}
