//! A manifest: its record and the dependencies it states, and what it has from others: the
//! workspaces it inherits from and those it is a member of.

mod ancestry;
mod dependency;
mod membership;
mod name;
mod record;

pub(crate) use ancestry::Ancestry;
pub(crate) use membership::Membership;
