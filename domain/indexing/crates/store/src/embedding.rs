//! One content-addressed cache for code, outlines and knowledge passages.

mod clusters;
pub(crate) mod knowledge;
mod members;

pub use crate::ranking::{cache::reconcile, encoder::Encoder};
pub(crate) use crate::ranking::{digests::DigestMap, vectors::Vectors};
pub use clusters::{Cluster, Link, cluster, project_clusters};
pub use knowledge::Knowledge;
pub use members::{Member, rank};
