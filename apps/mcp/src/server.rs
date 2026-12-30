use crate::ui;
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

/// One introduction for raw MCP connections and the optional plugin.
const ABOUT: &str = include_str!("guide.txt");

/// Who answers agents.
pub(crate) struct Server {
    toolbox: Arc<Toolbox>,
    ui: Arc<ui::Sessions>,
}

impl Server {
    pub(crate) fn new(toolbox: Toolbox) -> Self {
        Self { toolbox: Arc::new(toolbox), ui: Arc::default() }
    }
}

impl ServerHandler for Server {
    // stopslop:allow vague -- `rmcp` calls it so
    fn get_info(&self) -> ServerConfig {
        let tools = ServerCapabilities::builder().enable_tools().build();
        let instructions = self.toolbox.assignment().map_or_else(|| ABOUT.to_owned(), |id| {
            format!("Work only on assignment {id}. Call workflow_brief first. Read only its inputs with workflow_output. Submit at the current position. Project tools use the assigned checkout automatically. Ask the harness to resume blocked work.")
        });
        ServerConfig::new(tools)
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(instructions)
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let ui = self.toolbox.assignment().is_none().then(|| self.toolbox.scoped(ui::tool()));
        let all = self.toolbox.tools().into_iter().chain(ui);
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
        let ui = Arc::clone(&self.ui);
        let answer = spawn_blocking(move || {
            let arguments = arguments.unwrap_or_default();
            if name == ui::START && toolbox.assignment().is_none() {
                ui.start(&toolbox, arguments)
            } else {
                toolbox.call(&name, arguments)
            }
        });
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
