mod searxng;

use std::env;
use std::sync::Arc;
use anyhow::Result;
use rmcp::ErrorData;
use rmcp::model::{
    Implementation, ServerCapabilities, 
    InitializeResult, ProtocolVersion, Content,
    CallToolResult
};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::{tool, tool_router, tool_handler};
use schemars::JsonSchema;
use serde::Deserialize;
use searxng::SearxClient;
use rmcp::handler::server::ServerHandler;
use rmcp::transport::streamable_http_server::tower::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::ServiceExt;
use tokio::io::{stdin, stdout};

#[derive(Deserialize, JsonSchema)]
struct SearchArgs {
    /// The search query
    query: String,
    /// Number of URLs to return (default: 5)
    num_urls: Option<usize>,
    /// Optional search category (e.g., general, news, science)
    category: Option<String>,
}

struct SearxngService {
    client: SearxClient,
}

impl SearxngService {
    fn new(client: SearxClient) -> Self {
        Self { client }
    }
}

#[tool_router]
impl SearxngService {
    #[tool]
    /// Perform a search using SearXNG. Returns results with titles, URLs, and snippets.
    /// Specify `num_urls` to control the number of results (default: 5).
    async fn searxng_search(&self, Parameters(args): Parameters<SearchArgs>) -> Result<CallToolResult, ErrorData> {
        let response = self.client.search(&args.query, args.category.as_deref()).await
            .map_err(|e| ErrorData::internal_error(format!("Search failed: {}", e), None))?;
        
        let count = args.num_urls.unwrap_or(5);
        let mut output = format!("Search results for '{}':\n\n", response.query);
        for (i, result) in response.results.iter().take(count).enumerate() {
            output.push_str(&format!("{}. [{}]({})\n", i + 1, result.title, result.url));
            output.push_str(&format!("   {}\n\n", result.content));
        }

        if response.results.is_empty() {
            output.push_str("No results found.");
        }

        Ok(CallToolResult::success(vec![Content::text(output)]))
    }
}

#[tool_handler(router = Self::tool_router())]
impl ServerHandler for SearxngService {
    fn get_info(&self) -> InitializeResult {
        InitializeResult {
            protocol_version: ProtocolVersion::default(),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            server_info: Implementation {
                name: "searxng-mcp-server".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                description: Some("SearXNG search server".into()),
                icons: None,
                title: Some("SearXNG".into()),
                website_url: None,
            },
            instructions: None,
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let searxng_url = env::var("SEARXNG_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
    let service = Arc::new(SearxngService::new(SearxClient::new(&searxng_url)));

    let mode = env::var("MCP_TRANSPORT").unwrap_or_else(|_| "stdio".to_string());

    match mode.as_str() {
        "http" => {
            let config = StreamableHttpServerConfig::default();
            let session_manager = Arc::new(LocalSessionManager::default());
            
            let service_factory = {
                let service = service.clone();
                move || Ok(service.clone())
            };

            let mcp_service = StreamableHttpService::new(
                service_factory,
                session_manager,
                config,
            );

            let app = axum::Router::new().fallback_service(mcp_service);

            let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
            let addr = format!("0.0.0.0:{}", port);
            eprintln!("Starting MCP server on http://{}", addr);
            
            let listener = tokio::net::TcpListener::bind(addr).await?;
            axum::serve(listener, app).await?;
        }
        _ => {
            eprintln!("Starting MCP server on stdio");
            // Standard MCP pattern for stdio transport in rmcp
            let running_service = service.serve((stdin(), stdout())).await?;
            running_service.waiting().await?;
        }
    }

    Ok(())
}
