//! One tool registry and authorization boundary for MCP and the local UI.
mod tool;
pub use tool::Tool;

mod docs;
pub use docs::Docs;

mod architecture;
mod registry;
pub use registry::Toolbox;
