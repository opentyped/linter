//! One tool registry and authorization boundary for MCP and the local UI.
mod input;
pub use input::decode_body;

mod tool;
pub use tool::Tool;

mod docs;
pub use docs::Docs;

mod architecture;
mod registry;
pub use registry::Toolbox;
