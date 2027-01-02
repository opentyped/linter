use crate::{guide, reply, ui};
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

/// Who answers agents.
pub(crate) struct Server {
    toolbox: Arc<Toolbox>,
    ui: Option<Arc<ui::Sessions>>,
    instructions: String,
}

impl Server {
    pub(crate) fn new(toolbox: Toolbox) -> Self {
        let assignment = toolbox.assignment();
        Self {
            instructions: guide::instructions(assignment),
            ui: assignment.is_none().then(Arc::default),
            toolbox: Arc::new(toolbox),
        }
    }
}

impl ServerHandler for Server {
    // stopslop:allow vague -- `rmcp` calls it so
    fn get_info(&self) -> ServerConfig {
        let tools = ServerCapabilities::builder().enable_tools().build();
        ServerConfig::new(tools)
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(self.instructions.clone())
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let ui = self.ui.as_ref().map(|_| self.toolbox.scoped(ui::tool()));
        let all = self.toolbox.tools().into_iter().chain(ui);
        let all = all.map(|mut one| {
            reply::options(&one.name, &mut one.takes);
            Tool::new(one.name, one.description, Arc::new(one.takes))
        });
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
        let ui = self.ui.clone();
        let answer = spawn_blocking(move || {
            let arguments = arguments.unwrap_or_default();
            match ui {
                Some(sessions) if name == ui::START => sessions.start(&toolbox, arguments),
                _ => reply::Request::execute(&toolbox, &name, arguments),
            }
        });
        let answer = answer
            .await
            .map_err(|_worker| ErrorData::internal_error("tool worker failed", None))?;
        // What fails is for the agent to read.
        Ok(match answer {
            Ok(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
            Err(error) => {
                CallToolResult::error(vec![ContentBlock::text(reply::diagnostic(&error))])
            }
        }
        .into())
    }
}
