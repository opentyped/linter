//! A design graph for software requirements. An assertion describes a relationship.
//! A flow selects successive uses of those relationships. Simulation has no external effects.

mod assertion;
mod concept;
pub mod flow;
mod graph;
pub mod logic;
mod projection;
mod rule;
mod triple;
pub mod vocabulary;

pub use assertion::{Assertion, Evidence, Senses};
pub use concept::{Concept, Sense, norm};
pub use graph::{Decision, Graph, Pending};
pub use projection::{Edge, Projection};
pub use rule::{Effect, Op, Rule, Test};
pub use triple::{Mode, Participant, Triple};
