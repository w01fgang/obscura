use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, Content, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo,
    },
    schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler,
};
use serde::Deserialize;
use tokio::sync::{mpsc, oneshot};

use crate::worker::BrowserRequest;

const DEFAULT_WAIT: &str = "networkidle0";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FetchPageParams {
    /// URL to fetch (must include scheme, e.g. https://example.com).
    pub url: String,
    /// Output format: "text" (default) or "html".
    #[serde(default)]
    pub format: Option<String>,
    /// Wait condition: "load", "domcontentloaded", "networkidle0" (default), "networkidle2".
    #[serde(default)]
    pub wait_until: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EvalPageParams {
    /// URL to fetch before evaluating.
    pub url: String,
    /// JavaScript expression to evaluate in the page context. Result is returned as JSON.
    pub js: String,
    /// Wait condition: "load", "domcontentloaded", "networkidle0" (default), "networkidle2".
    #[serde(default)]
    pub wait_until: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ScrapePagesParams {
    /// List of URLs to fetch in parallel.
    pub urls: Vec<String>,
    /// Output format: "text" (default) or "html".
    #[serde(default)]
    pub format: Option<String>,
    /// Wait condition: "load", "domcontentloaded", "networkidle0" (default), "networkidle2".
    #[serde(default)]
    pub wait_until: Option<String>,
}

#[derive(Clone)]
pub struct ObscuraMcp {
    tx: mpsc::Sender<BrowserRequest>,
    // Read by code generated from #[tool_handler]; the dead-code lint can't see through the macro.
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl ObscuraMcp {
    pub fn new(tx: mpsc::Sender<BrowserRequest>) -> Self {
        Self {
            tx,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Fetch a web page and return its rendered content. Executes inline + external scripts before extraction."
    )]
    async fn fetch_page(
        &self,
        Parameters(p): Parameters<FetchPageParams>,
    ) -> Result<CallToolResult, McpError> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(BrowserRequest::FetchPage {
                url: p.url,
                format: p.format.unwrap_or_else(|| "text".to_string()),
                wait_until: p.wait_until.unwrap_or_else(|| DEFAULT_WAIT.to_string()),
                reply,
            })
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let content = rx
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(content)]))
    }

    #[tool(
        description = "Fetch a page and evaluate a JavaScript expression in its context. Returns the JSON-serialized result."
    )]
    async fn eval_page(
        &self,
        Parameters(p): Parameters<EvalPageParams>,
    ) -> Result<CallToolResult, McpError> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(BrowserRequest::EvalPage {
                url: p.url,
                js: p.js,
                wait_until: p.wait_until.unwrap_or_else(|| DEFAULT_WAIT.to_string()),
                reply,
            })
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let value = rx
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(
            value.to_string(),
        )]))
    }

    #[tool(
        description = "Fetch multiple URLs in parallel and return their content. Per-URL errors are reported in the result, not as a tool failure."
    )]
    async fn scrape_pages(
        &self,
        Parameters(p): Parameters<ScrapePagesParams>,
    ) -> Result<CallToolResult, McpError> {
        let (reply, rx) = oneshot::channel();
        self.tx
            .send(BrowserRequest::ScrapePages {
                urls: p.urls,
                format: p.format.unwrap_or_else(|| "text".to_string()),
                wait_until: p.wait_until.unwrap_or_else(|| DEFAULT_WAIT.to_string()),
                reply,
            })
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let results = rx
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let json = serde_json::to_string(&results)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        Ok(CallToolResult::success(vec![Content::text(json)]))
    }
}

#[tool_handler]
impl ServerHandler for ObscuraMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info({
                let mut imp = Implementation::from_build_env();
                imp.name = env!("CARGO_PKG_NAME").to_string();
                imp.version = env!("CARGO_PKG_VERSION").to_string();
                imp
            })
            .with_protocol_version(ProtocolVersion::V_2024_11_05)
            .with_instructions(
                "Obscura headless browser tools. fetch_page: render a page and return text/html. eval_page: run a JS expression in a page. scrape_pages: parallel fetch of multiple URLs."
                    .to_string(),
            )
    }
}
