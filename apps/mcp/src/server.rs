use std::sync::Arc;

use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
};
use tokio::task::spawn_blocking;
use toolbox::Toolbox;

/// What an agent is told of all this before it asks for anything.
const ABOUT: &str = "\
Use code_search to locate code or code_outline to browse a package. Pass one or more targets directly to code_expand for source, \
dependencies and consumers. Use code_impact before changes. Possible matches are unverified. \
Use arch_overview for layers and placement, arch_dependencies for dependency direction and order violations, arch_rules for reference and arch_check after edits. \
Read the project goal with docs_read(id=goal) and relevant documents with docs_read(path=...). \
After edits call docs_read(stale=true), review changed files and update each stale document with docs_save before finishing. \
For first setup run linter init then linter seed in the project directory. List workflows with catalog_read(kind=workflow). Use workflow_start for new work or workflow_status to resume. \
Follow the current assignment and delegation instructions. workflow_mark returns the next task. \
For setup interview the person, present the exact arch/arch.spec proposal and wait for UI or CLI approval. \
Use workflow_apply at change/specification. Never approve or accept findings on the person's behalf.";

/// Who answers agents.
pub(crate) struct Server {
    toolbox: Arc<Toolbox>,
}

impl Server {
    pub(crate) fn new(toolbox: Toolbox) -> Self {
        Self { toolbox: Arc::new(toolbox) }
    }
}

impl ServerHandler for Server {
    // linter:allow vague -- `rmcp` calls it so
    fn get_info(&self) -> ServerConfig {
        let tools = ServerCapabilities::builder().enable_tools().build();
        ServerConfig::new(tools)
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(ABOUT)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let all = self.toolbox.tools().into_iter();
        let all = all.map(|one| Tool::new(one.name, one.description, Arc::new(one.takes)));
        Ok(ListToolsResult::with_all_items(all.collect()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let toolbox = Arc::clone(&self.toolbox);
        let CallToolRequestParams { name, arguments, .. } = request;
        // It reads a whole codebase: others are answered meanwhile.
        let answer = spawn_blocking(move || toolbox.call(&name, arguments.unwrap_or_default()));
        let answer = answer
            .await
            .map_err(|_worker| ErrorData::internal_error("tool worker failed", None))?;
        // What fails is for the agent to read.
        let text = |text: String| vec![ContentBlock::text(text)];
        Ok(match answer {
            Ok(answer) => CallToolResult::success(text(answer)),
            Err(error) => CallToolResult::structured_error(serde_json::json!(error)),
        }
        .into())
    }
}
