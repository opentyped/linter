use std::sync::Arc;

use crate::toolbox::Toolbox;
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
};
use tokio::task::spawn_blocking;

/// What an agent is told of all this before it asks for anything.
const ABOUT: &str = "\
Finds code in a repository, and holds it to the architecture its `arch/arch.spec` writes down.

To know code: `explore` answers a question in one go, with the code, how it hangs together and what uses it. \
Ask that before you search text or open files. `like` finds what does the same already: ask before you write \
it again. `impact` and `affected` say what a change goes to. What is `maybe` is so by its name alone: look \
before you rely on it.

Where there is an `arch.spec`: `overview` is the whole project. Call `place` before you add or move a file, and \
`check` with the files you changed before you are done. Fix the code; change the spec only when the person \
asks for that.

Where there is none, and the person wants structure held: `describe` with `arch.spec` says how one is written, \
`init` writes one to begin with, `catalog` lists every rule, `describe` gives one whole and `add` takes it in. \
Propose the layers to the person before you write them. After each change of the spec, `lock`. `gaps` is what \
is left to describe.

To have a repository judged, as the person asks: `plan` says which agents of your own to start, in which order, each \
told by `architect`, and who writes the report.";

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
        let answer =
            answer.await.map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        // What fails is for the agent to read.
        let text = |text: String| vec![ContentBlock::text(text)];
        Ok(match answer {
            Ok(answer) => CallToolResult::success(text(answer)),
            Err(error) => CallToolResult::error(text(format!("{error:#}"))),
        }
        .into())
    }
}
