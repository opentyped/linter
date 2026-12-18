use setting::Setting;

use crate::{layer::Chain, line::Line, name::Name, node::Node, refusal::Refusal, scope::Scope};

/// A line a rule judges: the rule's name, what the line gives it, the layers around it, and where it does not hold.
#[derive(Clone, Debug)]
pub struct Check {
    rule: Name,
    setting: Setting,
    chain: Chain,
    written: String,
    excepts: Vec<Scope>,
    line: Line,
}

impl Check {
    /// What `node`, a line of no word of the spec's own, asks inside the layers of `chain`.
    ///
    /// # Errors
    ///
    /// When a value is none a rule reads, a property is given twice, or an `except` of it does not read.
    pub(crate) fn read(node: Node, chain: &Chain) -> Result<Self, Refusal> {
        let is_except = |inner: Node| inner.word() == "except";
        // The `except` lines are the spec's, and not the rule's: those inside the others are.
        let setting = node.setting(&|inner| !is_except(inner))?;
        let excepts = node.inside().into_iter().filter(|inner| is_except(*inner));
        let excepts = excepts.map(Scope::justified).collect::<Result<_, _>>()?;
        let (rule, written) = (Name::from(node.word()), node.written().to_owned());
        Ok(Self { rule, setting, chain: chain.clone(), written, excepts, line: node.line() })
    }

    /// The name of the rule that judges it.
    #[must_use]
    pub fn rule(&self) -> &Name {
        &self.rule
    }

    /// The line as its rule reads it: its arguments, properties and the lines inside, but its `except` lines.
    #[must_use]
    pub fn setting(&self) -> &Setting {
        &self.setting
    }

    /// The layers around it, the outermost first; none at the top.
    #[must_use]
    pub fn chain(&self) -> &Chain {
        &self.chain
    }

    /// It as written.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.written
    }

    /// Where it does not hold.
    #[must_use]
    pub fn excepts(&self) -> &[Scope] {
        &self.excepts
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
