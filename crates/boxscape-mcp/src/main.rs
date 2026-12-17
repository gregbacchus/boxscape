//! Stateless PNG rendering over MCP stdio (INV-I2).
use base64::{Engine, prelude::BASE64_STANDARD};
use boxscape_core::{
    Limits,
    diag::{Diagnostic, ValidationReport, code},
    render,
    resolver::InMemoryResolver,
};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::router::tool::ToolRouter,
    model::{
        CallToolResult, ContentBlock, Implementation, JsonObject, ServerCapabilities, ServerConfig,
    },
    tool, tool_handler, tool_router,
};
use serde_json::{Value, json};

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RenderInput {
    /// Inline Boxscape YAML. Only built-in themes are available over stdio.
    diagram: String,
    /// Replace the theme list with the current default, preserving inline styles.
    #[serde(default)]
    default_theme: bool,
}

#[derive(Clone)]
struct Server {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Server {
    #[tool(
        description = "Render inline Boxscape YAML as a PNG image with dimensions and diagnostics. No filesystem access. Example: {\"diagram\":\"boxscape: \\\"0.1\\\"\\nelements:\\n  a:\\n    type: box\\n    text: API\\n\"}",
        input_schema = rmcp::model::object(json!(schemars::schema_for!(RenderInput))),
        annotations(read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false)
    )]
    fn render_png(arguments: JsonObject) -> CallToolResult {
        // Decode here to keep argument errors in the same structured envelope as diagram errors.
        let input: RenderInput = match serde_json::from_value(Value::Object(arguments)) {
            Ok(input) => input,
            Err(err) => {
                let diagnostic = Diagnostic::error(code::SCHEMA_WRONG_TYPE, err.to_string())
                    .with_hint(
                        "Provide diagram as a YAML string and optional default_theme as a boolean.",
                    );
                return CallToolResult::structured_error(json!(ValidationReport::new(vec![
                    diagnostic
                ])));
            }
        };
        match render::png(
            input.diagram.as_bytes(),
            &Limits::default(),
            &InMemoryResolver::new(),
            input.default_theme,
        ) {
            Ok(image) => {
                let mut result = CallToolResult::structured(json!({
                    "schema_version":"1", "width":image.width, "height":image.height,
                    "diagnostics":image.diagnostics,
                }));
                result.content.push(ContentBlock::image(
                    BASE64_STANDARD.encode(image.bytes),
                    "image/png",
                ));
                result
            }
            Err(report) => CallToolResult::structured_error(json!(report)),
        }
    }
}

#[allow(clippy::unused_async_trait_impl)] // rmcp generates async trait methods.
#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_server_info(
            Implementation::new(boxscape_mcp::SERVER_NAME, boxscape_core::version()),
        )
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = Server {
        tool_router: Server::tool_router(),
    };
    server
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
