use crate::architect::Globs;

/// How an architect sees the code.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Sight<'a> {
    /// With every tool of the MCP server, the root as their directory.
    Tools,
    /// Only these files, and no tool.
    Files(&'a Globs),
}
