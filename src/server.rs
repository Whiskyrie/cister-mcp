//! MCP layer: one thin tool per `tools::*` function.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;

use crate::tools;

const INSTRUCTIONS: &str = "cister drives each code change through six gated stages. Call cister_next first and after every step, and do what it says. Approve only after the human agrees.";

#[derive(Deserialize, schemars::JsonSchema)]
pub struct NameArg {
    /// Change name (optional when only one change is open)
    pub name: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct NewArg {
    /// Change name: lowercase letters, digits and '-'
    pub name: String,
}

#[derive(Clone)]
pub struct CisterServer {
    cwd: PathBuf,
    tool_router: ToolRouter<Self>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn reply(r: Result<String, String>) -> Result<CallToolResult, McpError> {
    Ok(match r {
        Ok(s) => CallToolResult::success(vec![ContentBlock::text(s)]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    })
}

#[tool_router]
impl CisterServer {
    pub fn new(cwd: PathBuf) -> Self {
        Self {
            cwd,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Create the cister/ folder in the current directory")]
    async fn cister_init(&self) -> Result<CallToolResult, McpError> {
        reply(tools::init(&self.cwd))
    }

    #[tool(description = "Start a new change")]
    async fn cister_new(
        &self,
        Parameters(a): Parameters<NewArg>,
    ) -> Result<CallToolResult, McpError> {
        reply(tools::new(&self.cwd, &a.name))
    }

    #[tool(description = "List open changes with their stage, then archived changes")]
    async fn cister_list(&self) -> Result<CallToolResult, McpError> {
        reply(tools::list(&self.cwd))
    }

    #[tool(
        description = "Show the stage of a change, what is missing and what to do now. Call it first and after every step."
    )]
    async fn cister_next(
        &self,
        Parameters(a): Parameters<NameArg>,
    ) -> Result<CallToolResult, McpError> {
        reply(tools::next(&self.cwd, a.name.as_deref()))
    }

    #[tool(
        description = "Approve brief.md or spec.md of a change. Call it only after the human has read the file and agreed in the conversation."
    )]
    async fn cister_approve(
        &self,
        Parameters(a): Parameters<NameArg>,
    ) -> Result<CallToolResult, McpError> {
        reply(tools::approve(&self.cwd, a.name.as_deref(), now()))
    }

    #[tool(
        description = "Run the project's saved test command (test_command in cister/config.toml) and record the result in verify.md."
    )]
    async fn cister_verify(
        &self,
        Parameters(a): Parameters<NameArg>,
    ) -> Result<CallToolResult, McpError> {
        let cwd = self.cwd.clone();
        // the user's test suite runs synchronously; keep it off the async threads
        let r = tokio::task::spawn_blocking(move || tools::verify(&cwd, a.name.as_deref(), now()))
            .await
            .unwrap_or_else(|e| Err(format!("verify task failed: {e}")));
        reply(r)
    }

    #[tool(
        description = "Archive a finished change: keep its spec and move it to the dated archive"
    )]
    async fn cister_archive(
        &self,
        Parameters(a): Parameters<NameArg>,
    ) -> Result<CallToolResult, McpError> {
        reply(tools::archive(&self.cwd, a.name.as_deref(), now()))
    }

    #[tool(description = "Check every change for skipped gates (for CI)")]
    async fn cister_validate(&self) -> Result<CallToolResult, McpError> {
        reply(tools::validate(&self.cwd))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for CisterServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("cister-mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
