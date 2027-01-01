//! A graph describes relationships between entities under one ontology.
//! Independent flows visit named entities across graphs. Simulation has no external effects.

mod assertion;
mod concept;
mod entity;
pub mod flow;
mod graph;
pub mod logic;
mod projection;
mod review;
mod rule;
mod scenario;
mod schema;
mod triple;
pub mod vocabulary;

pub use assertion::{Assertion, Evidence, Senses};
pub use concept::{Concept, Sense, norm};
pub use entity::Entity;
pub use graph::{Graph, ReadingGuide};
pub use projection::{Edge, Projection};
pub use review::{Decision, Pending};
pub use rule::{Effect, Op, Rule, Test};
pub use schema::{
    Display, EntityType, Group, Link, Ontology, Property, PropertyKind, Relation, Rows, check_name,
};
pub use triple::{Mode, Triple};
