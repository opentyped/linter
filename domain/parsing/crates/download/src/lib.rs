//! What is fetched from the network, once: where it is, and where it is kept by its SHA-256, so
//! that what was kept is had again without the network, and can be nothing else.

mod address;
mod cache;
mod sha256;

pub use address::Address;
pub use cache::Cache;
pub use sha256::Sha256;
