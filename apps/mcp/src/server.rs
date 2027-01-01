use crate::{preload::Preload, ui};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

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
    anywhere: Option<Arc<Preload>>,
}

impl Server {
    pub(crate) fn new(toolbox: Toolbox, directory: Option<&Path>) -> Self {
        let assignment = toolbox.assignment();
        Self {
            instructions: Preload::instructions(directory, assignment),
            ui: assignment.is_none().then(Arc::default),
            anywhere: directory.is_none().then(Arc::default),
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
        let ui = self.ui.clone();
        let anywhere = self.anywhere.clone();
        let answer = spawn_blocking(move || {
            let arguments = arguments.unwrap_or_default();
            // A harness may forward assignment briefs and output pages verbatim.
            let directory = arguments
                .get("directory")
                .filter(|_| {
                    name != "workflow_output"
                        && !arguments.contains_key(workflow::Question::ASSIGNMENT)
                })
                .and_then(|d| d.as_str())
                .map(PathBuf::from);
            let result = match ui {
                Some(sessions) if name == ui::START => sessions.start(&toolbox, arguments),
                _ => toolbox.call(&name, arguments),
            };
            result.map(|text| {
                let mut content = vec![ContentBlock::text(text)];
                if let (Some(skills), Some(path)) = (anywhere, directory)
                    && let Some(message) = skills.select(&path)
                {
                    content.push(ContentBlock::text(message));
                }
                content
            })
        });
        let answer = answer
            .await
            .map_err(|_worker| ErrorData::internal_error("tool worker failed", None))?;
        // What fails is for the agent to read.
        Ok(match answer {
            Ok(content) => CallToolResult::success(content),
            Err(error) => CallToolResult::structured_error(serde_json::json!(error)),
        }
        .into())
    }
}
