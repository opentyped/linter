use std::{ops::Deref, str::FromStr};

use crate::{draft::Draft, refusal::Refusal};

/// What `arch.spec` says: a draft whose every check calls a rule it declares.
#[derive(Clone, Debug)]
pub struct Spec(Draft);

impl Spec {
    /// Its path, from the root.
    // linter:allow once -- a rule is compiled apart, and knows nothing of this
    pub const FILE: &str = "arch/arch.spec";
}

impl TryFrom<Draft> for Spec {
    type Error = Refusal;

    /// `draft`, when it declares every rule its checks call.
    fn try_from(draft: Draft) -> Result<Self, Self::Error> {
        let undeclared = draft.undeclared().next();
        let refusal = undeclared.map(|check| {
            Refusal::new(
                check.line(),
                format!("no `rule \"{0}\" \"<url>\"` is declared: linter add {0}", check.rule()),
            )
        });
        refusal.map_or(Ok(Self(draft)), Err)
    }
}

/// A spec is read from its text.
impl FromStr for Spec {
    type Err = Refusal;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse::<Draft>()?.try_into()
    }
}

/// A spec is a draft that is finished: it is asked the same.
impl Deref for Spec {
    type Target = Draft;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
