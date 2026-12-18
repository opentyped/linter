//! What is fetched from the network, kept where this program keeps it by its SHA-256: what was
//! kept once is had again without the network, and can be nothing else.

mod cache;
mod sha256;

pub use cache::Cache;
pub use sha256::Sha256;
