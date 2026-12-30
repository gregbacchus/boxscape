//! Stateless PNG rendering over MCP stdio (INV-I2).
use base64::{Engine, prelude::BASE64_STANDARD};
use boxscape_core::{
    Limits,
    diag::{Diagnostic, ValidationReport, code},
    icons, render,
    resolver::InMemoryResolver,
};
use boxscape_mcp::skills;
use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt,
    handler::server::router::tool::ToolRouter,
    model::{
        CallToolResult, ContentBlock, GetSkillRequestParams, GetSkillResult, Implementation,
        JsonObject, ListResourcesResult, ListSkillsResult, PaginatedRequestParams,
        ReadResourceDirectoryRequestParams, ReadResourceDirectoryResult, ReadResourceRequestParams,
        ReadResourceResponse, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RenderInput {
    /// Inline Boxscape YAML. Only built-in themes are available over stdio.
    diagram: String,
    /// Replace the theme list with the current default, preserving inline styles.
    #[serde(default)]
    default_theme: bool,
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct FindIconInput {
    /// Words to look for, such as `queue` or `managed identity`.
    query: String,
    /// Only this library: ai, aws, azure, brand, file, gcp, k8s or lucide.
    library: Option<String>,
    /// Most names to return, 1 to 50 (default 10).
    limit: Option<usize>,
}

fn find_icon_response(arguments: JsonObject) -> CallToolResult {
    let error = |message: String| {
        CallToolResult::structured_error(json!({
            "schema_version": "1",
            "error": {"code": "schema.wrong_type", "message": message,
                "hint": "Give `query`, and optionally `library` (ai, aws, azure, file, gcp, k8s, lucide, brand) and `limit`."}
        }))
    };
    let input: FindIconInput = match serde_json::from_value(Value::Object(arguments)) {
        Ok(input) => input,
        Err(err) => return error(err.to_string()),
    };
    if let Some(library) = &input.library
        && !icons::libraries()
            .chain([icons::BRAND])
            .any(|l| l == library)
    {
        return error(format!("No library is called '{library}'."));
    }
    let found = icons::search(
        &input.query,
        input.library.as_deref(),
        input.limit.unwrap_or(10),
        boxscape_brands::installed()
            .and_then(|b| icons::open(&b))
            .as_ref(),
    );
    CallToolResult::structured(icons::search_value(&found))
}

#[derive(Clone)]
struct Server {
    tool_router: ToolRouter<Self>,
    worker: RenderWorker,
}

type Job = Box<dyn FnOnce() + Send>;

/// Keep large allocations on one worker, independent of stdio's blocking pool.
#[derive(Clone)]
struct RenderWorker(mpsc::Sender<Job>);

impl RenderWorker {
    fn start() -> std::io::Result<Self> {
        let (sender, mut jobs) = mpsc::channel::<Job>(1);
        std::thread::Builder::new()
            .name("boxscape-render".into())
            .spawn(move || {
                while let Some(job) = jobs.blocking_recv() {
                    job();
                }
            })?;
        Ok(Self(sender))
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, ErrorData> {
        let (reply, result) = oneshot::channel();
        self.0
            .send(Box::new(move || {
                // Cancellation drops the receiver, including while this job waits.
                if !reply.is_closed() {
                    let _ = reply.send(work());
                }
            }))
            .await
            .map_err(|_| ErrorData::internal_error("Render worker unavailable", None))?;
        result
            .await
            .map_err(|_| ErrorData::internal_error("Render worker failed", None))
    }
}

/// Built-in themes only; the one file read is the brand pack the user installed.
fn resolver() -> InMemoryResolver {
    match boxscape_brands::installed() {
        Some(pack) => InMemoryResolver::new().with_asset(icons::BRAND_ASSET, pack),
        None => InMemoryResolver::new(),
    }
}

fn render_response(arguments: JsonObject) -> CallToolResult {
    // Decode here to keep argument errors in the same structured envelope as diagram errors.
    let input: RenderInput = match serde_json::from_value(Value::Object(arguments)) {
        Ok(input) => input,
        Err(err) => {
            let diagnostic = Diagnostic::error(code::SCHEMA_WRONG_TYPE, err.to_string()).with_hint(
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
        &resolver(),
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

#[tool_router]
impl Server {
    #[tool(
        description = "Install the optional brand logos (`icon: brand:<name>`), needed when a diagram reports icon.pack_not_installed. Downloads one pinned 20 MB release, verifies it and writes it to the user's data folder. Ask the user first. Example: {}",
        input_schema = rmcp::model::object(json!({"type":"object","properties":{},"additionalProperties":false})),
        annotations(read_only_hint=false, destructive_hint=false, idempotent_hint=true, open_world_hint=true)
    )]
    async fn install_brand_icons(&self) -> Result<CallToolResult, ErrorData> {
        self.worker
            .run(
                || match boxscape_brands::dir().and_then(|d| boxscape_brands::install(None, &d)) {
                    Ok(done) => CallToolResult::structured(done.value()),
                    Err(e) => CallToolResult::structured_error(e.envelope()),
                },
            )
            .await
    }

    #[tool(
        description = "Find the names of built-in icons (AWS, Azure and Entra, Google Cloud, Kubernetes, file types, user interface) to use as `icon:` in a diagram. Every word must match; best first. Example: {\"query\":\"object storage\",\"library\":\"aws\"}",
        input_schema = rmcp::model::object(json!(schemars::schema_for!(FindIconInput))),
        annotations(read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false)
    )]
    fn find_icon(arguments: JsonObject) -> CallToolResult {
        find_icon_response(arguments)
    }

    #[tool(
        description = "Render inline Boxscape YAML as a PNG image with dimensions and diagnostics. Reads no files of yours. Example: {\"diagram\":\"boxscape: \\\"0.1\\\"\\nelements:\\n  a:\\n    type: box\\n    text: API\\n\"}",
        input_schema = rmcp::model::object(json!(schemars::schema_for!(RenderInput))),
        annotations(read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false)
    )]
    async fn render_png(
        &self,
        arguments: JsonObject,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        tokio::select! {
            biased;
            ()=context.ct.cancelled()=>Err(ErrorData::invalid_request("Render canceled",None)),
            result=self.worker.run(move || render_response(arguments))=>result,
        }
    }

    #[tool(
        description = "Read boxscape's built-in how-to guides ('skills') for drawing diagrams. With no arguments, lists the skills. With `name`, returns that skill's SKILL.md. With `name` and `path`, returns a supporting file (a reference or an example). Start with name `draw-diagram`. Use this when your client does not show boxscape skills as resources. Example: {\"name\":\"draw-diagram\"}",
        input_schema = rmcp::model::object(json!(schemars::schema_for!(skills::GetSkillInput))),
        annotations(read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false)
    )]
    fn get_skill(arguments: JsonObject) -> CallToolResult {
        let input: skills::GetSkillInput = match serde_json::from_value(Value::Object(arguments)) {
            Ok(input) => input,
            Err(err) => {
                return CallToolResult::structured_error(json!({
                    "schema_version": "1",
                    "error": {"code": "schema.wrong_type", "message": err.to_string(),
                        "hint": "Provide optional string fields `name` and `path` only."}
                }));
            }
        };
        match skills::get_skill_tool(&input) {
            Ok((value, text)) => {
                let mut result = CallToolResult::structured(value);
                result.content = vec![ContentBlock::text(text)];
                result
            }
            Err(err) => CallToolResult::structured_error(err.envelope()),
        }
    }

    #[tool(
        description = "Find a worked boxscape example diagram by what it shows, for example 'swim lane with labeled connectors' or 'badge on a box'. Returns ranked matches (skill, path, title, tags). Set include_content to get the full YAML to adapt. No match returns an empty list and a hint listing the available tags. Example: {\"query\":\"decision diamond\",\"include_content\":true}",
        input_schema = rmcp::model::object(json!(schemars::schema_for!(skills::FindExampleInput))),
        annotations(read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false)
    )]
    fn find_example(arguments: JsonObject) -> CallToolResult {
        let input: skills::FindExampleInput = match serde_json::from_value(Value::Object(arguments))
        {
            Ok(input) => input,
            Err(err) => {
                return CallToolResult::structured_error(
                    boxscape_core::skills::SkillsError::ExampleQuery {
                        reason: err.to_string(),
                    }
                    .envelope(),
                );
            }
        };
        match skills::find_example_tool(&input) {
            Ok((value, text)) => {
                let mut result = CallToolResult::structured(value);
                result.content = vec![ContentBlock::text(text)];
                result
            }
            Err(err) => CallToolResult::structured_error(err.envelope()),
        }
    }
}

#[allow(clippy::unused_async_trait_impl)] // rmcp generates async trait methods.
#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_skills_with_directory_read()
                .build(),
        )
        .with_instructions(skills::INSTRUCTIONS)
        .with_server_info(Implementation::new(
            boxscape_mcp::SERVER_NAME,
            boxscape_core::version(),
        ))
    }

    async fn list_skills(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListSkillsResult, ErrorData> {
        Ok(skills::list_skills())
    }

    async fn get_skill(
        &self,
        request: GetSkillRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetSkillResult, ErrorData> {
        skills::get_skill(&request.uri)
    }

    async fn read_resource_directory(
        &self,
        request: ReadResourceDirectoryRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceDirectoryResult, ErrorData> {
        skills::read_directory(&request.uri)
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(skills::resources()))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        skills::read_resource(&request.uri).map(Into::into)
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = Server {
        tool_router: Server::tool_router(),
        worker: RenderWorker::start()?,
    };
    server
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

#[cfg(test)]
#[tokio::test]
async fn render_work_leaves_the_protocol_thread() -> Result<(), Box<dyn std::error::Error>> {
    let worker = RenderWorker::start()?;
    let protocol = std::thread::current().id();
    let render = || std::thread::current().id();
    let id = worker.run(render).await?;
    assert_ne!(id, protocol);
    assert_eq!(id, worker.run(render).await?);
    Ok(())
}

#[cfg(test)]
#[tokio::test]
async fn canceled_queued_job_is_skipped() -> Result<(), Box<dyn std::error::Error>> {
    let worker = RenderWorker::start()?;
    let (release, hold) = oneshot::channel();
    let (ready, started) = oneshot::channel();
    let first = worker.clone();
    let running = tokio::spawn(async move {
        first
            .run(move || {
                let _ = ready.send(());
                let _ = hold.blocking_recv();
            })
            .await
    });
    started.await?;
    let (notify, received) = oneshot::channel();
    {
        let queued = worker.run(move || notify.send(()));
        tokio::pin!(queued);
        tokio::select! {
            biased;
            _=&mut queued=>return Err("queued work ran concurrently".into()),
            ()=tokio::task::yield_now()=>{}
        }
    }
    let _ = release.send(());
    running.await??;
    worker.run(|| ()).await?;
    assert!(received.await.is_err());
    Ok(())
}
