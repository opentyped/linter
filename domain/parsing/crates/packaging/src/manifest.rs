//! A manifest: its record, made whole here, and what it has from others.

mod ancestry;
mod dependency;
mod membership;
mod name;
mod record;

pub(crate) use ancestry::Ancestry;
pub(crate) use membership::Membership;
