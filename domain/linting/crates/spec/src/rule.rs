//! A rule, and what it may run.

mod permission;

pub use permission::Permission;

use crate::{
    address::Address, keyword::Keyword, line::Line, module::Module, name::Name, node::Node,
    refusal::Refusal,
};

/// What judges checks: the name they call it by, where its module is, and what it may run.
#[derive(Clone, Debug)]
pub struct Rule {
    name: Name,
    address: Address,
    permissions: Vec<Permission>,
}

impl Rule {
    /// What `node`, a `rule` line, declares.
    ///
    /// # Errors
    ///
    /// When it is not two texts, the first a word of the spec, or has a property or a line inside but `run`.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        // The lines inside are its `run`s, each read at its own line.
        let [name, address] = node.read(&|_| false, |setting| {
            let texts = setting.texts().map_err(|it| node.refuse(it))?;
            let Ok(texts) = <[String; 2]>::try_from(texts) else {
                return Err(node.refuse("rule \"<name>\" \"<url>\""));
            };
            match Keyword::of(&texts[0]) {
                Some(keyword) => {
                    Err(node.refuse(format!("`{}` is the spec's own word", keyword.as_str())))
                }
                None => Ok(texts),
            }
        })?;
        let permissions =
            node.inside().into_iter().map(Self::run).collect::<Result<Vec<_>, _>>()?;
        let (name, address) = (Name::from(name.as_str()), Address::new(address, node.line()));
        Ok(Self { name, address, permissions: permissions.concat() })
    }

    /// The permissions of `node`, a `run` line inside a rule.
    fn run(node: Node) -> Result<Vec<Permission>, Refusal> {
        if node.word() != "run" {
            return Err(
                node.refuse(format!("a rule may only be allowed to `run`, not `{}`", node.word()))
            );
        }
        node.read(&|_| true, |setting| {
            let texts = setting.texts().map_err(|it| node.refuse(it))?;
            let permissions = texts.iter().map(|text| Permission::read(text));
            let permissions = permissions.collect::<Option<Vec<_>>>().filter(|all| !all.is_empty());
            permissions.ok_or_else(|| node.refuse("`run` takes the commands the rule may run"))
        })
    }

    /// What checks call it.
    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Where its module is.
    #[must_use]
    pub fn address(&self) -> &Address {
        &self.address
    }

    /// What it may run.
    #[must_use]
    pub fn permissions(&self) -> &[Permission] {
        &self.permissions
    }

    /// It as a module the spec names.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        Module::Rule(self.name.as_str(), self.address.as_str())
    }

    /// Its line in the spec, where its address is written.
    #[must_use]
    pub fn line(&self) -> Line {
        self.address.line()
    }
}
