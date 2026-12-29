//! Work with slash-separated repository paths and globs on any system.
//!
//! ```
//! let sources: path::Glob = "src/**/*.rs".parse().unwrap();
//! let file = path::below("app/src/net/client.rs", "app").unwrap();
//! assert!(sources.matches(file));
//! assert_eq!(path::directory(file), "src/net");
//! ```

mod below;
mod directory;
mod glob;

pub use below::below;
pub use directory::directory;
pub use glob::Glob;
