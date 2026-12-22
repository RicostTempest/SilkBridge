use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{Request, StatusCode},
    response::Response,
    routing::{any, get, post, put},
    Json, Router,
};
use axum::http::{HeaderValue, Method};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use url::Url;
use tower_http::cors::{Any, CorsLayer};
use tokio::{task::JoinSet, time::{timeout, Duration}};

use crate::{
    error::AppError,
    models::{ApiFlow, BackupDocument, BackupFlow, BackupProject, BackupSource, CredentialDeleteRequest, CredentialRequest, CreateFlow, CreateProject, CreateSource, DebugRequest, FlowNodeRun, FlowRun, InspectSource, Project, RunFlow, RuntimeConfig, SwaggerSource, TokenResolveRequest, UpdateProject, UpdateRuntimeConfig, UpdateSource},
    state::AppState,
};
use crate::{authenticators, executor, swagger};

pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://tauri.localhost"),
            HeaderValue::from_static("https://tauri.localhost"),
            HeaderValue::from_static("http://localhost:5173"),
            HeaderValue::from_static("http://127.0.0.1:5173"),
            HeaderValue::from_static("http://localhost:5500"),
            HeaderValue::from_static("http://127.0.0.1:5500"),
        ])
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH, Method::HEAD, Method::OPTIONS])
        .allow_headers(Any);
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/tools/plugins", get(authenticators::list_plugins).post(authenticators::import_plugin))
        .route("/api/v1/tools/plugins/template", get(authenticators::template))
        .route("/api/v1/tools/plugins/{id}", put(authenticators::set_enabled).delete(authenticators::delete_plugin))
        .route("/api/v1/tools/profiles", get(authenticators::list_profiles).post(authenticators::create_profile))
        .route("/api/v1/tools/profiles/{id}", put(authenticators::update_profile).delete(authenticators::delete_profile))
        .route("/api/v1/tools/profiles/{id}/run", post(authenticators::run_profile))
        .route("/api/v1/codex/capabilities", get(capabilities))
        .route("/api/v1/runtime/config", get(get_runtime_config).put(update_runtime_config))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route("/api/v1/projects/{project_id}", get(get_project).put(update_project).delete(delete_project))
        .route(
            "/api/v1/projects/{project_id}/sources",
            get(list_sources).post(create_source),
        )
        .route("/api/v1/projects/{project_id}/sources/{source_id}", put(update_source).delete(delete_source))
        .route("/api/v1/credentials", post(save_credential).delete(delete_credential))
        .route("/api/v1/projects/{project_id}/sources/{source_id}/refresh", post(refresh_source))
        .route("/api/v1/projects/{project_id}/sources/{source_id}/definition", get(source_definition))
        .route("/api/v1/projects/{project_id}/sources/{source_id}/openapi", get(source_openapi))
        .route("/api/v1/projects/{project_id}/debug/request", post(debug_request))
        .route("/api/v1/projects/{project_id}/authenticator/token", post(resolve_authenticator_token))
        .route("/api/v1/projects/{project_id}/sources/heartbeat", post(heartbeat_sources))
        .route("/api/v1/projects/{project_id}/flows", get(list_flows).post(create_flow))
        .route("/api/v1/projects/{project_id}/flows/{flow_id}", put(update_flow).get(get_flow).delete(delete_flow))
        .route("/api/v1/projects/{project_id}/flows/{flow_id}/validate", post(validate_project_flow))
        .route("/api/v1/projects/{project_id}/flows/{flow_id}/runs", post(run_project_flow).get(list_project_flow_runs))
        .route("/api/v1/projects/{project_id}/flow-workspace/variables", get(list_flow_workspace_variables).delete(clear_flow_workspace_variables))
        .route("/api/v1/projects/{project_id}/flow-runs/{run_id}", get(get_project_flow_run))
        .route("/api/v1/sources/inspect", post(inspect_source))
        .route("/api/v1/projects/{project_id}/operations", get(list_operations))
        .route("/api/v1/projects/{project_id}/openapi", get(merged_openapi))
        .route("/api/v1/backup/export", get(export_backup))
        .route("/api/v1/backup/import", post(import_backup))
        // Public project proxy namespace. The project prefix is the only
        // project identifier exposed to callers; API paths follow it directly.
        .route("/{prefix}/swagger-source/v2", get(proxy_swagger2_by_prefix))
        .route("/{prefix}/swagger-source/v3", get(proxy_swagger3_by_prefix))
        .route("/{prefix}/{*path}", any(proxy_request_by_prefix))
        // Keep the original source-addressed routes available for existing
        // bookmarks and generated documents.
        .route("/proxy/{prefix}/projects/{project_id}/sources/{source_id}/swagger2-json", get(proxy_swagger2_json))
        .route("/proxy/{prefix}/projects/{project_id}/sources/{source_id}/swagger3-json", get(proxy_swagger3_json))
        .route("/proxy/{prefix}/projects/{project_id}/sources/{source_id}/{*path}", any(proxy_request))
        .with_state(state)
        .layer(cors)
}

async fn get_runtime_config(State(state): State<AppState>) -> Result<Json<RuntimeConfig>, AppError> {
    let value = sqlx::query_scalar::<_, String>("SELECT value FROM workbench_settings WHERE key = 'listen_port'")
        .fetch_optional(&state.db).await?.unwrap_or_else(|| "7363".into());
    let listen_port = value.parse::<u16>().map_err(|_| AppError::Execution("默认监听端口配置无效".into()))?;
    Ok(Json(RuntimeConfig { listen_port }))
}

async fn update_runtime_config(State(state): State<AppState>, Json(input): Json<UpdateRuntimeConfig>) -> Result<Json<RuntimeConfig>, AppError> {
    if !(1024..=65535).contains(&input.listen_port) {
        return Err(AppError::InvalidInput("监听端口必须在 1024 到 65535 之间".into()));
    }
    sqlx::query("INSERT INTO workbench_settings (key, value, updated_at) VALUES ('listen_port', ?, CURRENT_TIMESTAMP) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = CURRENT_TIMESTAMP")
        .bind(input.listen_port.to_string()).execute(&state.db).await?;
    Ok(Json(RuntimeConfig { listen_port: input.listen_port }))
}

fn verify_proxy_prefix(project: &Project, prefix: &str, project_id: i64) -> Result<(), AppError> {
    let expected = project.proxy_prefix.as_deref().filter(|value| !value.trim().is_empty()).map(|value| value.trim_matches('/').to_ascii_lowercase()).unwrap_or_else(|| format!("project-{project_id}"));
    if expected != prefix.trim_matches('/').to_ascii_lowercase() {
        return Err(AppError::InvalidInput("代理前缀与项目不匹配".into()));
    }
    Ok(())
}

async fn project_by_proxy_prefix(db: &SqlitePool, prefix: &str) -> Result<Project, AppError> {
    let normalized = normalize_proxy_prefix(prefix)?;
    sqlx::query_as::<_, Project>(
        "SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at
         FROM projects WHERE lower(trim(proxy_prefix, '/')) = ?",
    )
    .bind(normalized)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::InvalidInput("代理前缀未找到对应项目".into()))
}

async fn source_for_proxy(db: &SqlitePool, project_id: i64) -> Result<SwaggerSource, AppError> {
    let source_id = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM swagger_sources WHERE project_id = ? AND enabled = 1 ORDER BY weight DESC, id LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::InvalidInput("项目没有启用的 Swagger 环境".into()))?;
    source_by_project(db, project_id, source_id).await
}

async fn proxy_swagger2_by_prefix(State(state): State<AppState>, Path(prefix): Path<String>) -> Result<Json<Value>, AppError> {
    let project = project_by_proxy_prefix(&state.db, &prefix).await?;
    let source = source_for_proxy(&state.db, project.id).await?;
    let mut document = fetch_source_with_policy(&state, project.id, &source).await?;
    set_proxy_swagger2_base(&mut document, &project);
    Ok(Json(document))
}

async fn proxy_swagger3_by_prefix(State(state): State<AppState>, Path(prefix): Path<String>) -> Result<Json<Value>, AppError> {
    let project = project_by_proxy_prefix(&state.db, &prefix).await?;
    let source = source_for_proxy(&state.db, project.id).await?;
    let raw = fetch_source_with_policy(&state, project.id, &source).await?;
    let mut document = swagger::swagger2_to_openapi3(&raw)?;
    swagger::prefix_paths(&mut document, &join_route_prefix(project.base_path.as_deref(), source.route_prefix.as_deref()));
    set_proxy_server(&mut document, &project);
    Ok(Json(document))
}

async fn proxy_request_by_prefix(
    State(state): State<AppState>,
    Path((prefix, path)): Path<(String, String)>,
    request: Request<Body>,
) -> Result<Response, AppError> {
    let project = project_by_proxy_prefix(&state.db, &prefix).await?;
    let source = source_for_proxy(&state.db, project.id).await?;
    let definition = fetch_source_with_policy(&state, project.id, &source).await?;
    forward_proxy_request(&state, &source, &definition, &path, request).await
}

async fn proxy_swagger2_json(State(state): State<AppState>, Path((prefix, project_id, source_id)): Path<(String, i64, i64)>) -> Result<Json<Value>, AppError> {
    let project = get_project_record(&state.db, project_id).await?;
    verify_proxy_prefix(&project, &prefix, project_id)?;
    let source = source_by_project(&state.db, project_id, source_id).await?;
    Ok(Json(fetch_source_with_policy(&state, project_id, &source).await?))
}

async fn proxy_swagger3_json(State(state): State<AppState>, Path((prefix, project_id, source_id)): Path<(String, i64, i64)>) -> Result<Json<Value>, AppError> {
    let project = get_project_record(&state.db, project_id).await?;
    verify_proxy_prefix(&project, &prefix, project_id)?;
    let source = source_by_project(&state.db, project_id, source_id).await?;
    let raw = fetch_source_with_policy(&state, project_id, &source).await?;
    let mut document = swagger::swagger2_to_openapi3(&raw)?;
    swagger::prefix_paths(&mut document, &join_route_prefix(project.base_path.as_deref(), source.route_prefix.as_deref()));
    set_proxy_server(&mut document, &project);
    Ok(Json(document))
}

fn set_proxy_swagger2_base(document: &mut Value, project: &Project) {
    let prefix = project_proxy_prefix(project);
    if let Some(object) = document.as_object_mut() {
        object.remove("host");
        object.remove("schemes");
        object.insert("basePath".into(), Value::String(format!("/{prefix}")));
    }
}

fn set_proxy_server(document: &mut Value, project: &Project) {
    let prefix = project_proxy_prefix(project);
    document["servers"] = json!([{ "url": format!("/{prefix}/") }]);
}

fn project_proxy_prefix(project: &Project) -> String {
    let fallback = format!("project-{}", project.id);
    project.proxy_prefix.as_deref().filter(|value| !value.trim().is_empty()).unwrap_or(&fallback).trim_matches('/').to_ascii_lowercase()
}

async fn proxy_request(
    State(state): State<AppState>,
    Path((prefix, project_id, source_id, path)): Path<(String, i64, i64, String)>,
    request: Request<Body>,
) -> Result<Response, AppError> {
    let project = get_project_record(&state.db, project_id).await?;
    verify_proxy_prefix(&project, &prefix, project_id)?;
    let source = source_by_project(&state.db, project_id, source_id).await?;
    let definition = fetch_source_with_policy(&state, project_id, &source).await?;
    forward_proxy_request(&state, &source, &definition, &path, request).await
}

async fn forward_proxy_request(
    state: &AppState,
    source: &SwaggerSource,
    definition: &Value,
    path: &str,
    request: Request<Body>,
) -> Result<Response, AppError> {
    let mut base = source_base_url(&source, &definition)?;
    if !base.path().ends_with('/') { base.set_path(&format!("{}/", base.path())); }
    let mut target = base.join(path.trim_start_matches('/')).map_err(|error| AppError::InvalidInput(format!("invalid proxy path: {error}")))?;
    if let Some(query) = request.uri().query() { target.set_query(Some(query)); }
    let method = reqwest::Method::from_bytes(request.method().as_str().as_bytes()).map_err(|error| AppError::InvalidInput(error.to_string()))?;
    let incoming_headers = request.headers().clone();
    let body = axum::body::to_bytes(request.into_body(), 32 * 1024 * 1024).await.map_err(|error| AppError::Execution(format!("读取代理请求失败: {error}")))?;
    let mut outbound = state.http.request(method, target);
    for (name, value) in &incoming_headers {
        if name != reqwest::header::HOST && name != reqwest::header::CONTENT_LENGTH { outbound = outbound.header(name, value); }
    }
    if let Some(reference) = source.credential_ref.as_deref() {
        let secret = crate::credentials::get_secret(reference)?;
        let header_name = source.auth_header.as_deref().filter(|name| !name.trim().is_empty()).unwrap_or("Authorization");
        if !incoming_headers.keys().any(|name| name.as_str().eq_ignore_ascii_case(header_name)) { outbound = outbound.header(header_name, secret); }
    }
    let response = outbound.body(body).send().await?;
    let status = response.status();
    let response_headers = response.headers().clone();
    let bytes = response.bytes().await?;
    let mut output = Response::builder().status(status);
    for (name, value) in &response_headers { output = output.header(name, value); }
    output.body(Body::from(bytes)).map_err(|error| AppError::Execution(format!("构造代理响应失败: {error}")))
}

fn source_base_url(source: &SwaggerSource, definition: &Value) -> Result<Url, AppError> {
    if let Some(server) = definition.get("servers").and_then(|value| value.as_array()).and_then(|values| values.first()).and_then(|value| value.get("url")).and_then(Value::as_str) {
        return Url::parse(server).or_else(|_| Url::parse(&source.url).and_then(|document_url| document_url.join(server))).map_err(|error| AppError::InvalidInput(format!("invalid API server URL: {error}")));
    }
    if let Some(host) = definition.get("host").and_then(Value::as_str) {
        let scheme = definition.get("schemes").and_then(Value::as_array).and_then(|items| items.first()).and_then(Value::as_str).unwrap_or("https");
        let base_path = definition.get("basePath").and_then(Value::as_str).unwrap_or("/");
        return Url::parse(&format!("{scheme}://{host}{base_path}")).map_err(|error| AppError::InvalidInput(format!("invalid Swagger host: {error}")));
    }
    let mut url = Url::parse(&source.url).map_err(|error| AppError::InvalidInput(error.to_string()))?;
    url.set_path("/");
    url.set_query(None);
    Ok(url)
}

async fn export_backup(State(state): State<AppState>) -> Result<Json<BackupDocument>, AppError> {
    let projects = sqlx::query_as::<_, Project>("SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at FROM projects ORDER BY id").fetch_all(&state.db).await?;
    let sources = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources ORDER BY id").fetch_all(&state.db).await?;
    let flows = sqlx::query_as::<_, ApiFlow>("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows ORDER BY id").fetch_all(&state.db).await?;
    Ok(Json(BackupDocument {
        format: "swagger-local-workbench-backup".into(), version: 1, exported_at: chrono::Utc::now().to_rfc3339(),
        projects: projects.into_iter().map(|project| BackupProject { source_id: project.id, name: project.name, icon: project.icon, description: project.description, base_path: project.base_path, proxy_prefix: project.proxy_prefix }).collect(),
        sources: sources.into_iter().map(|source| BackupSource { source_id: source.id, project_source_id: source.project_id, name: source.name, url: source.url, enabled: source.enabled }).collect(),
        flows: flows.into_iter().map(|flow| BackupFlow { source_id: flow.id, project_source_id: flow.project_id, name: flow.name, description: flow.description, definition: serde_json::from_str(&flow.definition_json).unwrap_or_else(|_| json!({"version":1,"nodes":[]})), input_schema: flow.input_schema_json.and_then(|value| serde_json::from_str(&value).ok()) }).collect(),
    }))
}

async fn import_backup(State(state): State<AppState>, Json(mut backup): Json<BackupDocument>) -> Result<Json<Value>, AppError> {
    if backup.format != "swagger-local-workbench-backup" || backup.version != 1 { return Err(AppError::InvalidInput("unsupported backup format".into())); }
    for flow in &mut backup.flows { authenticators::bind_flow_tools(&state.db, &mut flow.definition, true).await?; }
    let mut project_ids = std::collections::HashMap::new();
    for project in &backup.projects {
        let requested_prefix = project.proxy_prefix.as_deref().map(normalize_proxy_prefix).transpose()?;
        let proxy_prefix = if let Some(prefix) = requested_prefix.as_deref() {
            Some(available_import_proxy_prefix(&state.db, prefix, project.source_id).await?)
        } else { None };
        let result = sqlx::query("INSERT INTO projects (name, icon, description, base_path, proxy_prefix) VALUES (?, ?, ?, ?, ?)").bind(&project.name).bind(&project.icon).bind(&project.description).bind(&project.base_path).bind(&proxy_prefix).execute(&state.db).await?;
        let project_id = result.last_insert_rowid();
        if proxy_prefix.is_none() {
            sqlx::query("UPDATE projects SET proxy_prefix = ? WHERE id = ?").bind(format!("project-{project_id}")).bind(project_id).execute(&state.db).await?;
        }
        project_ids.insert(project.source_id, project_id);
    }
    for source in &backup.sources {
        if let Some(project_id) = project_ids.get(&source.project_source_id) {
            sqlx::query("INSERT INTO swagger_sources (project_id, name, url, enabled) VALUES (?, ?, ?, ?)").bind(project_id).bind(&source.name).bind(&source.url).bind(source.enabled).execute(&state.db).await?;
        }
    }
    let mut flow_count = 0;
    for flow in &backup.flows {
        if let Some(project_id) = project_ids.get(&flow.project_source_id) {
            let errors = executor::validate_definition(&flow.definition);
            if !errors.is_empty() { return Err(AppError::InvalidInput(format!("flow {} is invalid: {}", flow.name, errors.join("; ")))); }
            sqlx::query("INSERT INTO api_flows (project_id, name, description, definition_json, input_schema_json) VALUES (?, ?, ?, ?, ?)").bind(project_id).bind(&flow.name).bind(&flow.description).bind(flow.definition.to_string()).bind(flow.input_schema.as_ref().map(Value::to_string)).execute(&state.db).await?;
            flow_count += 1;
        }
    }
    Ok(Json(json!({"projects": project_ids.len(), "flows": flow_count})))
}

/// Handle one MCP JSON-RPC request for the standalone stdio server.
pub async fn handle_mcp_request(state: &AppState, request: Value) -> Result<Value, AppError> {
    let request_id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {"name": "swagger-local-workbench", "version": "0.1.0"}
        }),
        "tools/list" => mcp_tools(),
        "tools/call" => match call_mcp_tool(state, &params).await {
            Ok(value) => json!({"content": [{"type": "text", "text": value.to_string()}], "structuredContent": value}),
            Err(error) => json!({"content": [{"type": "text", "text": error.to_string()}], "isError": true}),
        },
        _ => return Ok(json!({"jsonrpc":"2.0", "id":request_id, "error":{"code":-32601,"message":"method not found"}})),
    };
    Ok(json!({"jsonrpc":"2.0", "id":request_id, "result":result}))
}

fn mcp_tools() -> Value {
    json!({"tools":[
        {"name":"list_api_operations","description":"List operations from cached Swagger sources in a project","inputSchema":{"type":"object","properties":{"project_id":{"type":"integer"}},"required":["project_id"]}},
        {"name":"get_api_operation","description":"Read one cached Swagger operation","inputSchema":{"type":"object","properties":{"source_id":{"type":"integer"},"method":{"type":"string"},"path":{"type":"string"}},"required":["source_id","method","path"]}},
        {"name":"create_flow","description":"Create a deterministic API flow definition","inputSchema":{"type":"object","properties":{"project_id":{"type":"integer"},"name":{"type":"string"},"definition":{"type":"object"},"description":{"type":"string"}},"required":["project_id","name","definition"]}},
        {"name":"validate_flow","description":"Validate a saved API flow","inputSchema":{"type":"object","properties":{"flow_id":{"type":"integer"}},"required":["flow_id"]}},
        {"name":"run_flow","description":"Run a saved API flow and record each node result","inputSchema":{"type":"object","properties":{"flow_id":{"type":"integer"},"input":{"type":"object"}},"required":["flow_id"]}},
        {"name":"get_flow_run","description":"Read a run and all node-level results","inputSchema":{"type":"object","properties":{"run_id":{"type":"integer"}},"required":["run_id"]}}
    ]})
}

async fn call_mcp_tool(state: &AppState, params: &Value) -> Result<Value, AppError> {
    let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    match name {
        "list_api_operations" => {
            let project_id = args.get("project_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("project_id is required".into()))?;
            let sources = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE project_id = ? AND enabled = 1 ORDER BY weight DESC, id").bind(project_id).fetch_all(&state.db).await?;
            let mut operations = Vec::new();
            for source in sources {
                let Some(cached) = source.cached_swagger_json else { continue; };
                let definition: Value = serde_json::from_str(&cached).map_err(|error| AppError::Execution(error.to_string()))?;
                let Some(paths) = definition.get("paths").and_then(Value::as_object) else { continue; };
                for (path, item) in paths {
                    if let Some(item) = item.as_object() { for (method, operation) in item {
                        if ["get", "post", "put", "patch", "delete", "head", "options"].contains(&method.as_str()) {
                            operations.push(json!({"sourceId":source.id,"sourceName":source.name,"method":method.to_uppercase(),"path":path,"operationId":operation.get("operationId"),"summary":operation.get("summary"),"parameters":operation.get("parameters").cloned().unwrap_or_else(|| json!([])),"requestBody":operation.get("requestBody").cloned().unwrap_or_else(|| json!({})),"responses":operation.get("responses").cloned().unwrap_or_else(|| json!({}))}));
                        }
                    }}
                }
            }
            Ok(json!(operations))
        }
        "get_api_operation" => {
            let source_id = args.get("source_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("source_id is required".into()))?;
            let method = args.get("method").and_then(Value::as_str).ok_or_else(|| AppError::InvalidInput("method is required".into()))?.to_lowercase();
            let path = args.get("path").and_then(Value::as_str).ok_or_else(|| AppError::InvalidInput("path is required".into()))?;
            let cached: Option<String> = sqlx::query_scalar("SELECT cached_swagger_json FROM swagger_sources WHERE id = ? AND enabled = 1").bind(source_id).fetch_optional(&state.db).await?;
            let cached = cached.ok_or_else(|| AppError::InvalidInput(format!("source not found or not cached: {source_id}")))?;
            let definition: Value = serde_json::from_str(&cached).map_err(|error| AppError::Execution(error.to_string()))?;
            let encoded_path = path.replace('~', "~0").replace('/', "~1");
            let operation = definition.pointer(&format!("/paths/{encoded_path}/{method}")).cloned().ok_or_else(|| AppError::InvalidInput(format!("operation not found: {method} {path}")))?;
            Ok(json!({"sourceId":source_id,"method":method.to_uppercase(),"path":path,"operation":operation}))
        }
        "create_flow" => {
            let project_id = args.get("project_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("project_id is required".into()))?;
            let name = args.get("name").and_then(Value::as_str).ok_or_else(|| AppError::InvalidInput("name is required".into()))?;
            let definition = args.get("definition").ok_or_else(|| AppError::InvalidInput("definition is required".into()))?;
            let errors = executor::validate_definition(definition);
            if !errors.is_empty() { return Err(AppError::InvalidInput(errors.join("; "))); }
            let result = sqlx::query("INSERT INTO api_flows (project_id, name, description, definition_json) VALUES (?, ?, ?, ?)").bind(project_id).bind(name.trim()).bind(args.get("description").and_then(Value::as_str)).bind(definition.to_string()).execute(&state.db).await?;
            let flow_id = result.last_insert_rowid();
            Ok(json!({"id":flow_id,"name":name,"valid":true}))
        }
        "validate_flow" => {
            let flow_id = args.get("flow_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("flow_id is required".into()))?;
            let flow = flow_by_id(&state.db, flow_id).await?;
            let definition: Value = serde_json::from_str(&flow.definition_json).map_err(|error| AppError::Execution(error.to_string()))?;
            let errors = executor::validate_definition(&definition);
            Ok(json!({"valid":errors.is_empty(),"errors":errors}))
        }
        "run_flow" => {
            let flow_id = args.get("flow_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("flow_id is required".into()))?;
            let flow = flow_by_id(&state.db, flow_id).await?;
            let input = args.get("input").cloned().unwrap_or_else(|| json!({}));
            let run_id = executor::execute_flow(&state.db, &state.http, &flow, input).await?;
            get_run_payload(&state.db, run_id).await
        }
        "get_flow_run" => {
            let run_id = args.get("run_id").and_then(Value::as_i64).ok_or_else(|| AppError::InvalidInput("run_id is required".into()))?;
            get_run_payload(&state.db, run_id).await
        }
        _ => Err(AppError::InvalidInput(format!("unknown MCP tool: {name}"))),
    }
}

async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok(Json(json!({
        "status": "ok",
        "service": "swagger-local-workbench",
        "database": "ok"
    })))
}

async fn capabilities() -> Json<Value> {
    Json(json!({
        "service": "swagger-local-workbench",
        "version": "0.1",
        "execution": {"deterministic": false, "arbitrary_script": true, "imported_js_tools": true, "tool_protocol": "silkbridge-tool-v1"},
        "nodeTypes": ["API_REQUEST"],
        "legacyNodeTypes": ["DATA_TRANSFORM", "SET_VARIABLE", "ASSERT", "CONDITION", "FOR_EACH", "TOOL", "CODE_RUN"],
        "tools": ["list_api_operations", "get_api_operation", "create_flow", "validate_flow", "run_flow", "get_flow_run"]
    }))
}

async fn list_operations(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<Json<Vec<crate::models::ApiOperation>>, AppError> {
    let sources = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE project_id = ? AND enabled = 1 ORDER BY weight DESC, id")
        .bind(project_id).fetch_all(&state.db).await?;
    let mut operations = Vec::new();
    for source in sources {
        let Some(cached) = source.cached_swagger_json else { continue; };
        let definition: Value = serde_json::from_str(&cached).map_err(|error| AppError::Execution(error.to_string()))?;
        let Some(paths) = definition.get("paths").and_then(Value::as_object) else { continue; };
        for (path, item) in paths {
            let Some(item) = item.as_object() else { continue; };
            for (method, operation) in item {
                if !["get", "post", "put", "patch", "delete", "head", "options"].contains(&method.as_str()) { continue; }
                operations.push(crate::models::ApiOperation { source_id: source.id, source_name: source.name.clone(), method: method.to_uppercase(), path: path.clone(), operation_id: operation.get("operationId").and_then(Value::as_str).map(str::to_owned), summary: operation.get("summary").or_else(|| operation.get("description")).and_then(Value::as_str).map(str::to_owned), parameters: operation.get("parameters").cloned().unwrap_or_else(|| json!([])), request_body: operation.get("requestBody").cloned().unwrap_or_else(|| json!({})), responses: operation.get("responses").cloned().unwrap_or_else(|| json!({})) });
            }
        }
    }
    Ok(Json(operations))
}

async fn merged_openapi(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<Json<Value>, AppError> {
    let project = get_project_record(&state.db, project_id).await?;
    let sources = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE project_id = ? AND enabled = 1 ORDER BY weight DESC, id").bind(project_id).fetch_all(&state.db).await?;
    let mut documents = Vec::new();
    let mut warnings = Vec::new();
    for source in sources {
        let raw = match fetch_source_with_policy(&state, project_id, &source).await {
            Ok(document) => document,
            Err(error) if source.cache_policy.eq_ignore_ascii_case("OPTIONAL") => { warnings.push(format!("{} 拉取失败且无可用缓存，已跳过: {error}", source.name)); continue; },
            Err(error) => return Err(error),
        };
        let mut document = swagger::swagger2_to_openapi3(&raw)?;
        let prefix = join_route_prefix(project.base_path.as_deref(), source.route_prefix.as_deref());
        swagger::prefix_paths(&mut document, &prefix);
        documents.push(document);
    }
    let mut merged = swagger::merge_documents(&documents)?;
    if !warnings.is_empty() { merged["x-workbench-warnings"] = json!(warnings); }
    Ok(Json(merged))
}

async fn source_openapi(State(state): State<AppState>, Path((project_id, source_id)): Path<(i64, i64)>) -> Result<Json<Value>, AppError> {
    let source = source_by_project(&state.db, project_id, source_id).await?;
    let project = get_project_record(&state.db, project_id).await?;
    let raw = fetch_source_with_policy(&state, project_id, &source).await?;
    let mut document = swagger::swagger2_to_openapi3(&raw)?;
    swagger::prefix_paths(&mut document, &join_route_prefix(project.base_path.as_deref(), source.route_prefix.as_deref()));
    set_proxy_server(&mut document, &project);
    Ok(Json(document))
}

async fn fetch_source_with_policy(state: &AppState, project_id: i64, source: &SwaggerSource) -> Result<Value, AppError> {
    // Opening the workbench should be usable from the last known document. A refresh is
    // an explicit action in the UI and calls the refresh endpoint before this GET.
    if let Some(cached) = source.cached_swagger_json.as_deref() {
        return serde_json::from_str(cached)
            .map_err(|error| AppError::Execution(format!("cached Swagger document is invalid: {error}")));
    }
    match refresh_source_inner(state, project_id, source.id).await {
        Ok(refreshed) => refreshed.cached_swagger_json.as_deref().and_then(|raw| serde_json::from_str(raw).ok())
            .ok_or_else(|| AppError::Execution("refreshed Swagger document is unavailable".into())),
        Err(error) if source.cache_policy.eq_ignore_ascii_case("FALLBACK") || source.cache_policy.eq_ignore_ascii_case("OPTIONAL") => {
            if let Some(cached) = source.cached_swagger_json.as_deref() {
                serde_json::from_str(cached).map_err(|parse_error| AppError::Execution(parse_error.to_string()))
            } else if source.cache_policy.eq_ignore_ascii_case("OPTIONAL") {
                Ok(json!({"openapi":"3.0.3","info":{"title":source.name,"version":"1.0.0"},"paths":{}}))
            } else { Err(error) }
        }
        Err(error) => Err(error),
    }
}

async fn get_project_record(db: &SqlitePool, project_id: i64) -> Result<Project, AppError> {
    Ok(sqlx::query_as::<_, Project>("SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at FROM projects WHERE id = ?").bind(project_id).fetch_one(db).await?)
}

fn join_route_prefix(project: Option<&str>, source: Option<&str>) -> String {
    [project, source].into_iter().flatten().map(str::trim).filter(|value| !value.is_empty() && *value != "/")
        .map(|value| value.trim_matches('/')).filter(|value| !value.is_empty()).collect::<Vec<_>>().join("/")
}

async fn list_projects(State(state): State<AppState>) -> Result<Json<Vec<Project>>, AppError> {
    let projects = sqlx::query_as::<_, Project>(
        "SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at
         FROM projects ORDER BY id",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(projects))
}

async fn create_project(
    State(state): State<AppState>,
    Json(input): Json<CreateProject>,
) -> Result<(StatusCode, Json<Project>), AppError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::InvalidInput("project name cannot be empty".into()));
    }
    let requested_proxy_prefix = input.proxy_prefix.as_deref().map(normalize_proxy_prefix).transpose()?;
    if let Some(prefix) = requested_proxy_prefix.as_deref() {
        ensure_proxy_prefix_available(&state.db, prefix, None).await?;
    }
    let result = sqlx::query(
        "INSERT INTO projects (name, icon, description, base_path, header_filters, proxy_prefix) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(input.icon)
    .bind(input.description)
    .bind(input.base_path)
    .bind(input.header_filters)
    .bind(requested_proxy_prefix.clone())
    .execute(&state.db)
    .await?;
    let project_id = result.last_insert_rowid();
    if requested_proxy_prefix.is_none() {
        sqlx::query("UPDATE projects SET proxy_prefix = ? WHERE id = ?")
            .bind(format!("project-{project_id}")).bind(project_id).execute(&state.db).await?;
    }
    let project = sqlx::query_as::<_, Project>(
        "SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at
         FROM projects WHERE id = ?",
    )
    .bind(project_id)
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(project)))
}

async fn get_project(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<Json<Project>, AppError> {
    let project = sqlx::query_as::<_, Project>("SELECT id, name, icon, description, base_path, header_filters, proxy_prefix, created_at, updated_at FROM projects WHERE id = ?")
        .bind(project_id).fetch_one(&state.db).await?;
    Ok(Json(project))
}

async fn update_project(State(state): State<AppState>, Path(project_id): Path<i64>, Json(input): Json<UpdateProject>) -> Result<Json<Project>, AppError> {
    let current = get_project_record(&state.db, project_id).await?;
    let name = input.name.as_deref().map(str::trim).unwrap_or(&current.name);
    if name.is_empty() { return Err(AppError::InvalidInput("project name cannot be empty".into())); }
    let icon = input.icon.or(current.icon);
    let description = input.description.or(current.description);
    let base_path = input.base_path.or(current.base_path);
    let header_filters = input.header_filters.or(current.header_filters);
    let proxy_prefix = match input.proxy_prefix.as_deref() {
        Some(value) => Some(normalize_proxy_prefix(value)?),
        None => current.proxy_prefix.or_else(|| Some(format!("project-{project_id}"))),
    };
    if let Some(prefix) = proxy_prefix.as_deref() {
        ensure_proxy_prefix_available(&state.db, prefix, Some(project_id)).await?;
    }
    sqlx::query("UPDATE projects SET name = ?, icon = ?, description = ?, base_path = ?, header_filters = ?, proxy_prefix = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(name).bind(icon).bind(description).bind(base_path).bind(header_filters).bind(proxy_prefix).bind(project_id).execute(&state.db).await?;
    get_project(State(state), Path(project_id)).await
}

fn normalize_proxy_prefix(value: &str) -> Result<String, AppError> {
    let prefix = value.trim().trim_matches('/').to_ascii_lowercase();
    let valid = !prefix.is_empty()
        && prefix.len() <= 64
        && prefix.as_bytes().first().is_some_and(|byte| byte.is_ascii_alphanumeric())
        && prefix.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if !valid {
        return Err(AppError::InvalidInput("代理前缀只能使用字母、数字、短横线和下划线，长度不超过 64 个字符".into()));
    }
    Ok(prefix)
}

async fn ensure_proxy_prefix_available(db: &SqlitePool, prefix: &str, except_project_id: Option<i64>) -> Result<(), AppError> {
    let conflict = if let Some(project_id) = except_project_id {
        sqlx::query_scalar::<_, i64>("SELECT id FROM projects WHERE lower(trim(proxy_prefix, '/')) = ? AND id <> ? LIMIT 1")
            .bind(prefix).bind(project_id).fetch_optional(db).await?
    } else {
        sqlx::query_scalar::<_, i64>("SELECT id FROM projects WHERE lower(trim(proxy_prefix, '/')) = ? LIMIT 1")
            .bind(prefix).fetch_optional(db).await?
    };
    if conflict.is_some() {
        return Err(AppError::InvalidInput(format!("代理前缀“/{prefix}”已被其他项目使用")));
    }
    Ok(())
}

async fn available_import_proxy_prefix(db: &SqlitePool, requested: &str, source_id: i64) -> Result<String, AppError> {
    let mut suffix = format!("-import-{}", source_id);
    let mut candidate = requested.to_owned();
    let mut attempt = 0_u32;
    loop {
        let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM projects WHERE lower(trim(proxy_prefix, '/')) = ?)")
            .bind(&candidate).fetch_one(db).await?;
        if !exists { return Ok(candidate); }
        attempt += 1;
        if attempt > 1 { suffix = format!("-import-{}-{attempt}", source_id); }
        let max_base_len = 64_usize.saturating_sub(suffix.len());
        candidate = format!("{}{suffix}", &requested[..requested.len().min(max_base_len)]);
    }
}

async fn delete_project(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM projects WHERE id = ?").bind(project_id).execute(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_sources(
    State(state): State<AppState>,
    Path(project_id): Path<i64>,
) -> Result<Json<Vec<SwaggerSource>>, AppError> {
    let sources = sqlx::query_as::<_, SwaggerSource>(
        "SELECT id, project_id, name, url, auth_header, credential_ref, enabled,
                weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id,
                sso_session_url, sso_token_url, sso_app_id, sso_session_account_field,
                sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field,
                sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at,
                last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at,
                last_fetch_status, last_fetch_error, created_at, updated_at
         FROM swagger_sources WHERE project_id = ? ORDER BY weight DESC, id",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(sources))
}

async fn create_source(
    State(state): State<AppState>,
    Path(project_id): Path<i64>,
    Json(input): Json<CreateSource>,
) -> Result<(StatusCode, Json<SwaggerSource>), AppError> {
    let name = input.name.trim();
    authenticators::validate_binding(&state.db, input.authenticator_type.as_deref(), input.authenticator_profile_id).await?;
    validate_http_url(&input.url)?;
    if name.is_empty() {
        return Err(AppError::InvalidInput("source name cannot be empty".into()));
    }
    if let Some(reference) = input.credential_ref.as_deref() {
        crate::credentials::get_secret(reference)?;
    }
    let result = sqlx::query(
        "INSERT INTO swagger_sources (project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(project_id)
    .bind(name)
    .bind(input.url)
    .bind(input.auth_header)
    .bind(input.credential_ref)
    .bind(input.enabled.unwrap_or(true))
    .bind(input.weight.unwrap_or(0))
    .bind(input.route_prefix)
    .bind(input.source_type.unwrap_or_else(|| "STABLE".into()))
    .bind(input.cache_policy.unwrap_or_else(|| "FALLBACK".into()))
    .bind(input.authenticator_type.unwrap_or_else(|| "NONE".into())).bind(input.authenticator_profile_id)
    .bind(input.sso_session_url).bind(input.sso_token_url).bind(input.sso_app_id)
    .bind(input.sso_session_account_field).bind(input.sso_session_app_id_field).bind(input.sso_session_code_json_path)
    .bind(input.sso_token_session_code_field).bind(input.sso_token_app_id_field).bind(input.sso_token_json_path)
    .execute(&state.db)
    .await?;
    let source = source_by_id(&state.db, result.last_insert_rowid()).await?;
    Ok((StatusCode::CREATED, Json(source)))
}

async fn update_source(State(state): State<AppState>, Path((project_id, source_id)): Path<(i64, i64)>, Json(input): Json<UpdateSource>) -> Result<Json<SwaggerSource>, AppError> {
    let name = input.name.trim();
    authenticators::validate_binding(&state.db, input.authenticator_type.as_deref(), input.authenticator_profile_id).await?;
    validate_http_url(&input.url)?;
    if name.is_empty() { return Err(AppError::InvalidInput("source name cannot be empty".into())); }
    sqlx::query("UPDATE swagger_sources SET name = ?, url = ?, auth_header = ?, credential_ref = ?, enabled = ?, weight = ?, route_prefix = ?, source_type = ?, cache_policy = ?, authenticator_type = ?, authenticator_profile_id = ?, sso_session_url = ?, sso_token_url = ?, sso_app_id = ?, sso_session_account_field = ?, sso_session_app_id_field = ?, sso_session_code_json_path = ?, sso_token_session_code_field = ?, sso_token_app_id_field = ?, sso_token_json_path = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND project_id = ?")
        .bind(name).bind(input.url).bind(input.auth_header).bind(input.credential_ref).bind(input.enabled.unwrap_or(true))
        .bind(input.weight.unwrap_or(0)).bind(input.route_prefix).bind(input.source_type.unwrap_or_else(|| "STABLE".into()))
        .bind(input.cache_policy.unwrap_or_else(|| "FALLBACK".into())).bind(input.authenticator_type.unwrap_or_else(|| "NONE".into())).bind(input.authenticator_profile_id)
        .bind(input.sso_session_url).bind(input.sso_token_url).bind(input.sso_app_id).bind(input.sso_session_account_field)
        .bind(input.sso_session_app_id_field).bind(input.sso_session_code_json_path).bind(input.sso_token_session_code_field)
        .bind(input.sso_token_app_id_field).bind(input.sso_token_json_path).bind(source_id).bind(project_id).execute(&state.db).await?;
    Ok(Json(source_by_id(&state.db, source_id).await?))
}

async fn delete_source(State(state): State<AppState>, Path((project_id, source_id)): Path<(i64, i64)>) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM swagger_sources WHERE id = ? AND project_id = ?").bind(source_id).bind(project_id).execute(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct HeartbeatQuery { source_id: Option<i64> }

async fn heartbeat_sources(State(state): State<AppState>, Path(project_id): Path<i64>, Query(query): Query<HeartbeatQuery>) -> Result<Json<Vec<SwaggerSource>>, AppError> {
    if let Some(source_id) = query.source_id { source_by_project(&state.db, project_id, source_id).await?; }
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM swagger_sources WHERE project_id = ? AND enabled = 1 AND (? IS NULL OR id = ?)").bind(project_id).bind(query.source_id).bind(query.source_id).fetch_all(&state.db).await?;
    let mut jobs = JoinSet::new();
    for source_id in ids {
        let state = state.clone();
        jobs.spawn(async move {
            let result = timeout(Duration::from_secs(5), refresh_source_inner(&state, project_id, source_id)).await;
            (state, source_id, result)
        });
    }
    while let Some(job) = jobs.join_next().await {
        let Ok((state, source_id, result)) = job else { continue };
        let error = match result {
            Ok(Ok(_)) => None,
            Ok(Err(error)) => Some(error.to_string()),
            Err(_) => Some("Swagger 来源检测超时（5 秒）".to_owned()),
        };
        if let Some(error) = error {
            let _ = sqlx::query("UPDATE swagger_sources SET fail_count = fail_count + 1, last_heartbeat_at = CURRENT_TIMESTAMP, last_heartbeat_status = 'FAILED', last_fetch_status = 'FAILED', last_fetch_error = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND project_id = ?")
                .bind(error).bind(source_id).bind(project_id).execute(&state.db).await;
        }
    }
    let sources = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE project_id = ? ORDER BY weight DESC, id").bind(project_id).fetch_all(&state.db).await?;
    Ok(Json(sources))
}

async fn resolve_authenticator_token(State(state): State<AppState>, Path(project_id): Path<i64>, Json(input): Json<TokenResolveRequest>) -> Result<Json<Value>, AppError> {
    let invocation = input.input.unwrap_or_else(|| if input.account.is_empty() { json!({}) } else { json!({"account":input.account}) });
    if !invocation.is_object() { return Err(AppError::InvalidInput("认证器 input 必须为对象".into())); }
    let account_value = invocation.get("account").and_then(Value::as_str).unwrap_or(&input.account).trim().to_owned();
    let account = account_value.as_str();
    if let Some(profile_id) = input.profile_id {
        // Roles choose a global tool profile directly, independently of API environments.
        sqlx::query_scalar::<_, i64>("SELECT id FROM projects WHERE id = ?")
            .bind(project_id).fetch_optional(&state.db).await?
            .ok_or_else(|| AppError::InvalidInput("项目不存在".into()))?;
        let output = authenticators::execute_profile(&state, profile_id, invocation).await?;
        return authenticators::token_result(output, account, input.token_header.filter(|v| !v.trim().is_empty())).map(Json);
    }
    // Legacy clients and backups can still resolve using their source configuration.
    let source_id = input.source_id.ok_or_else(|| AppError::InvalidInput("请选择角色使用的认证器参数方案".into()))?;
    let source = source_by_project(&state.db, project_id, source_id).await?;
    let header = input.token_header.filter(|v| !v.trim().is_empty()).or(source.auth_header.clone());
    let output = if source.authenticator_type == "JS_PLUGIN" {
        let id = source.authenticator_profile_id.ok_or_else(|| AppError::InvalidInput("请选择认证器参数方案".into()))?;
        authenticators::execute_profile(&state, id, invocation).await?
    } else if source.authenticator_type.eq_ignore_ascii_case("SSO_TWO_STEP") {
        // Preserve legacy source fields while using the same JS runtime as imported plugins.
        let params = json!({
            "sessionUrl": required(&source.sso_session_url,"Session URL",&source.name)?,
            "tokenUrl": required(&source.sso_token_url,"Token URL",&source.name)?,
            "appId": required(&source.sso_app_id,"App ID",&source.name)?,
            "sessionAccountField": legacy_field(&source.sso_session_account_field,"userId"),
            "sessionAppField": legacy_field(&source.sso_session_app_id_field,"sso_app"),
            "sessionCodePath": legacy_field(&source.sso_session_code_json_path,"sessionCode"),
            "tokenSessionField": legacy_field(&source.sso_token_session_code_field,"sessionCode"),
            "tokenAppField": legacy_field(&source.sso_token_app_id_field,"sso_app"),
            "tokenPath": legacy_field(&source.sso_token_json_path,"token")
        });
        authenticators::execute_script(state.http.clone(), authenticators::SSO_TEMPLATE.into(), params.as_object().unwrap().clone(), json!({"account":account})).await?
    } else { return Err(AppError::InvalidInput("当前环境未启用认证器".into())); };
    authenticators::token_result(output, account, header).map(Json)
}

fn legacy_field<'a>(value: &'a Option<String>, default: &'a str) -> &'a str {
    value.as_deref().filter(|v| !v.is_empty()).unwrap_or(default)
}

fn required(value: &Option<String>, label: &str, source_name: &str) -> Result<String, AppError> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
        .ok_or_else(|| AppError::InvalidInput(format!("来源“{source_name}”的认证器未配置: {label}")))
}

async fn source_by_project(db: &SqlitePool, project_id: i64, source_id: i64) -> Result<SwaggerSource, AppError> {
    Ok(sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE id = ? AND project_id = ?")
        .bind(source_id).bind(project_id).fetch_one(db).await?)
}

async fn save_credential(Json(input): Json<CredentialRequest>) -> Result<StatusCode, AppError> {
    crate::credentials::set_secret(&input.reference, &input.secret)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_credential(Json(input): Json<CredentialDeleteRequest>) -> Result<StatusCode, AppError> {
    crate::credentials::delete_secret(&input.reference)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn inspect_source(
    State(state): State<AppState>,
    Json(input): Json<InspectSource>,
) -> Result<Json<Value>, AppError> {
    validate_http_url(&input.url)?;
    let response = state.http.get(&input.url)
        .send()
        .await?
        .error_for_status()?;
    let definition = parse_swagger_response(response.bytes().await?)?;
    swagger::inspect_definition(input.url, &definition)?;
    Ok(Json(definition))
}

async fn refresh_source(State(state): State<AppState>, Path((project_id, source_id)): Path<(i64, i64)>) -> Result<Json<SwaggerSource>, AppError> {
    match refresh_source_inner(&state, project_id, source_id).await {
        Ok(source) => Ok(Json(source)),
        Err(error) => {
            // A refresh must not make an already usable workbench disappear. Keep
            // the last valid document available and expose the failure through the
            // source status fields instead.
            let source = source_by_project(&state.db, project_id, source_id).await?;
            if source.cached_swagger_json.is_some() {
                Ok(Json(source))
            } else {
                Err(error)
            }
        }
    }
}

async fn refresh_source_inner(state: &AppState, project_id: i64, source_id: i64) -> Result<SwaggerSource, AppError> {
    let source = source_by_project(&state.db, project_id, source_id).await?;
    let mut last_error = None;
    for candidate in swagger_url_candidates(&source.url) {
        validate_http_url(&candidate)?;
        let mut request = state.http.get(&candidate);
        if let Some(secret) = source.credential_ref.as_deref().and_then(|reference| crate::credentials::get_secret(reference).ok()) {
            let header_name = source.auth_header.as_deref().filter(|name| !name.trim().is_empty()).unwrap_or("Authorization");
            request = request.header(header_name, secret);
        }
        match request.send().await {
            Ok(response) => match response.error_for_status() {
                Ok(response) => match response.bytes().await {
                    Ok(bytes) => match parse_swagger_response(bytes) {
                        Ok(definition) if swagger::inspect_definition(candidate.clone(), &definition).is_ok() => {
                            sqlx::query("UPDATE swagger_sources SET url = ?, cached_swagger_json = ?, cached_at = CURRENT_TIMESTAMP, last_fetch_status = 'SUCCESS', last_fetch_error = NULL, fail_count = 0, last_heartbeat_at = CURRENT_TIMESTAMP, last_heartbeat_status = 'SUCCESS', last_fetched_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND project_id = ?")
                                .bind(&candidate).bind(definition.to_string()).bind(source_id).bind(project_id).execute(&state.db).await?;
                            return source_by_project(&state.db, project_id, source_id).await;
                        }
                        Ok(_) => last_error = Some("response is not Swagger/OpenAPI JSON".to_owned()),
                        Err(error) => last_error = Some(error.to_string()),
                    },
                    Err(error) => last_error = Some(format!("读取 Swagger 响应失败: {error}")),
                },
                Err(error) => last_error = Some(error.to_string()),
            },
            Err(error) => last_error = Some(error.to_string()),
        }
    }
    let message = last_error.unwrap_or_else(|| "failed to fetch Swagger document".into());
    sqlx::query("UPDATE swagger_sources SET fail_count = fail_count + 1, last_heartbeat_at = CURRENT_TIMESTAMP, last_heartbeat_status = 'FAILED', last_fetch_status = 'FAILED', last_fetch_error = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND project_id = ?")
        .bind(&message).bind(source_id).bind(project_id).execute(&state.db).await?;
    Err(AppError::Execution(message))
}

fn parse_swagger_response(bytes: impl AsRef<[u8]>) -> Result<Value, AppError> {
    let bytes = bytes.as_ref();
    let text = std::str::from_utf8(bytes)
        .map_err(|error| AppError::Execution(format!("远端 Swagger 文档不是 UTF-8: {error}")))?
        .trim_start_matches('\u{feff}');
    match serde_json::from_str::<Value>(text) {
        Ok(value) => Ok(value),
        Err(original_error) => {
            let repaired = quote_bare_json_tokens(text);
            if repaired == text {
                return Err(AppError::Execution(format!("远端 Swagger JSON 解析失败: {original_error}")));
            }
            serde_json::from_str::<Value>(&repaired).map_err(|repair_error| {
                AppError::Execution(format!(
                    "远端 Swagger JSON 解析失败: {original_error}; 宽松修复后仍无效: {repair_error}"
                ))
            })
        }
    }
}

/// Quote non-standard bare words such as `[否,是]` emitted by some Swagger 2
/// generators. Existing JSON strings and the JSON literals remain untouched.
fn quote_bare_json_tokens(input: &str) -> String {
    let mut output = String::with_capacity(input.len() + 32);
    let mut chars = input.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if in_string {
            output.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            output.push(ch);
            continue;
        }
        if ch.is_alphabetic() {
            let mut token = String::from(ch);
            while let Some(next) = chars.peek().copied() {
                if next.is_alphanumeric() || next == '_' || next == '-' {
                    token.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            match token.as_str() {
                "true" | "false" | "null" => output.push_str(&token),
                _ => {
                    output.push('"');
                    output.push_str(&token);
                    output.push('"');
                }
            }
            continue;
        }
        output.push(ch);
    }
    output
}

#[cfg(test)]
mod swagger_response_tests {
    use super::{parse_swagger_response, quote_bare_json_tokens};

    #[test]
    fn parses_swagger_examples_with_bare_chinese_literals() {
        let value = parse_swagger_response(r#"{"swagger":"2.0","paths":{},"definitions":{"SeriesItem":{"example":[否,是]}}}"#.as_bytes()).unwrap();
        assert_eq!(value["definitions"]["SeriesItem"]["example"][0], "否");
        assert_eq!(value["definitions"]["SeriesItem"]["example"][1], "是");
    }

    #[test]
    fn leaves_strings_and_json_literals_unchanged() {
        let value = parse_swagger_response(r#"{"text":"否,是","enabled":true,"missing":null}"#.as_bytes()).unwrap();
        assert_eq!(value["text"], "否,是");
        assert_eq!(value["enabled"], true);
        assert!(value["missing"].is_null());
        assert_eq!(quote_bare_json_tokens(r#"{"text":"not, a token"}"#), r#"{"text":"not, a token"}"#);
    }
}

fn swagger_url_candidates(url: &str) -> Vec<String> {
    let mut candidates = vec![url.to_owned()];
    let suffixes = ["/v2/api-docs", "/v3/api-docs", "/swagger/v1/swagger.json", "/swagger.json", "/api-docs"];
    let Ok(parsed) = Url::parse(url) else { return candidates };
    let path = parsed.path().trim_end_matches('/');
    if !suffixes.iter().any(|suffix| path.ends_with(suffix)) {
        for suffix in suffixes {
            let mut candidate = parsed.clone();
            candidate.set_path(&format!("{path}{suffix}"));
            candidates.push(candidate.to_string());
        }
    }
    candidates
}

async fn source_definition(State(state): State<AppState>, Path((project_id, source_id)): Path<(i64, i64)>) -> Result<Json<Value>, AppError> {
    let source = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE id = ? AND project_id = ?")
        .bind(source_id).bind(project_id).fetch_one(&state.db).await?;
    let definition = if let Some(cached) = source.cached_swagger_json { serde_json::from_str(&cached).map_err(|error| AppError::Execution(error.to_string()))? } else { return Err(AppError::InvalidInput("source has no cache; call refresh first".into())); };
    Ok(Json(definition))
}

async fn debug_request(State(state): State<AppState>, Path(project_id): Path<i64>, Json(input): Json<DebugRequest>) -> Result<Json<Value>, AppError> {
    let source = sqlx::query_as::<_, SwaggerSource>("SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE id = ? AND project_id = ?")
        .bind(input.source_id).bind(project_id).fetch_one(&state.db).await?;
    let definition: Value = source.cached_swagger_json.as_deref()
        .map(serde_json::from_str).transpose().map_err(|error| AppError::Execution(error.to_string()))?
        .ok_or_else(|| AppError::InvalidInput("source has no cached Swagger document; refresh it first".into()))?;

    let mut base = if let Some(server) = definition.pointer("/servers/0/url").and_then(Value::as_str) {
        Url::parse(server).or_else(|_| Url::parse(&source.url).and_then(|document_url| document_url.join(server)))
            .map_err(|error| AppError::InvalidInput(format!("invalid API server URL: {error}")))?
    } else if let Some(host) = definition.get("host").and_then(Value::as_str) {
        // Swagger 2 documents often omit `schemes`; keep the registered
        // environment protocol instead of silently upgrading HTTP to HTTPS.
        let source_scheme = Url::parse(&source.url).ok().map(|url| url.scheme().to_owned());
        let scheme = definition.get("schemes").and_then(Value::as_array).and_then(|items| items.first()).and_then(Value::as_str).or(source_scheme.as_deref()).unwrap_or("https");
        let base_path = definition.get("basePath").and_then(Value::as_str).unwrap_or("/");
        Url::parse(&format!("{scheme}://{host}{base_path}"))
            .map_err(|error| AppError::InvalidInput(format!("invalid Swagger host: {error}")))?
    } else {
        let mut url = Url::parse(&source.url).map_err(|error| AppError::InvalidInput(error.to_string()))?;
        url.set_path("/");
        url.set_query(None);
        url
    };
    if !base.path().ends_with('/') { base.set_path(&format!("{}/", base.path())); }
    let path = input.path.trim_start_matches('/');
    let mut url = base.join(path).map_err(|error| AppError::InvalidInput(error.to_string()))?;
    for (key, value) in &input.query { url.query_pairs_mut().append_pair(key, value); }

    let method = reqwest::Method::from_bytes(input.method.as_bytes()).map_err(|error| AppError::InvalidInput(error.to_string()))?;
    let mut request = state.http.request(method, url);
    for (name, value) in &input.headers { request = request.header(name, value); }
    if let Some(reference) = source.credential_ref.as_deref() {
        let secret = crate::credentials::get_secret(reference)?;
        let name = source.auth_header.as_deref().filter(|name| !name.trim().is_empty()).unwrap_or("Authorization");
        if !input.headers.keys().any(|header| header.eq_ignore_ascii_case(name)) { request = request.header(name, secret); }
    }
    if let Some(body) = input.body { request = request.body(body); }
    let response = request.send().await?;
    let status = response.status().as_u16();
    let headers = response.headers().iter().map(|(name, value)| (name.to_string(), json!([value.to_str().unwrap_or_default()]))).collect::<serde_json::Map<String, Value>>();
    let body = response.text().await?;
    Ok(Json(json!({"status":status,"headers":headers,"body":body})))
}

async fn list_flows(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<Json<Vec<ApiFlow>>, AppError> {
    Ok(Json(sqlx::query_as::<_, ApiFlow>("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE project_id = ? ORDER BY id").bind(project_id).fetch_all(&state.db).await?))
}

async fn list_flow_workspace_variables(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<Json<Value>, AppError> {
    Ok(Json(Value::Object(executor::workspace_variables(&state.db, project_id).await?)))
}

async fn clear_flow_workspace_variables(State(state): State<AppState>, Path(project_id): Path<i64>) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM flow_workspace_variables WHERE project_id = ?").bind(project_id).execute(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_flow(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>) -> Result<Json<ApiFlow>, AppError> {
    Ok(Json(flow_by_project(&state.db, project_id, flow_id).await?))
}

async fn create_flow(State(state): State<AppState>, Path(project_id): Path<i64>, Json(mut input): Json<CreateFlow>) -> Result<(StatusCode, Json<ApiFlow>), AppError> {
    let name = input.name.trim();
    if name.is_empty() { return Err(AppError::InvalidInput("flow name cannot be empty".into())); }
    authenticators::bind_flow_tools(&state.db, &mut input.definition, false).await?;
    let errors = executor::validate_definition(&input.definition);
    if !errors.is_empty() { return Err(AppError::InvalidInput(errors.join("; "))); }
    let result = sqlx::query("INSERT INTO api_flows (project_id, name, description, definition_json, input_schema_json) VALUES (?, ?, ?, ?, ?)")
        .bind(project_id).bind(name).bind(input.description)
        .bind(serde_json::to_string(&input.definition).map_err(|error| AppError::Execution(error.to_string()))?)
        .bind(input.input_schema.map(|value| serde_json::to_string(&value)).transpose().map_err(|error| AppError::Execution(error.to_string()))?)
        .execute(&state.db).await?;
    Ok((StatusCode::CREATED, Json(flow_by_id(&state.db, result.last_insert_rowid()).await?)))
}

async fn update_flow(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>, Json(mut input): Json<CreateFlow>) -> Result<Json<ApiFlow>, AppError> {
    authenticators::bind_flow_tools(&state.db, &mut input.definition, false).await?;
    let errors = executor::validate_definition(&input.definition);
    if !errors.is_empty() { return Err(AppError::InvalidInput(errors.join("; "))); }
    sqlx::query("UPDATE api_flows SET name = ?, description = ?, definition_json = ?, input_schema_json = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND project_id = ?")
        .bind(input.name.trim()).bind(input.description)
        .bind(serde_json::to_string(&input.definition).map_err(|error| AppError::Execution(error.to_string()))?)
        .bind(input.input_schema.map(|value| serde_json::to_string(&value)).transpose().map_err(|error| AppError::Execution(error.to_string()))?)
        .bind(flow_id).bind(project_id).execute(&state.db).await?;
    Ok(Json(flow_by_project(&state.db, project_id, flow_id).await?))
}

async fn delete_flow(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM api_flows WHERE id = ? AND project_id = ?").bind(flow_id).bind(project_id).execute(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn validate_project_flow(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>) -> Result<Json<Value>, AppError> {
    let flow = flow_by_project(&state.db, project_id, flow_id).await?;
    let definition: Value = serde_json::from_str(&flow.definition_json).map_err(|error| AppError::Execution(error.to_string()))?;
    let errors = executor::validate_definition(&definition);
    Ok(Json(json!({ "valid": errors.is_empty(), "errors": errors })))
}

async fn run_project_flow(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>, Json(input): Json<RunFlow>) -> Result<Json<Value>, AppError> {
    let flow = flow_by_project(&state.db, project_id, flow_id).await?;
    let run_id = executor::execute_flow(&state.db, &state.http, &flow, input.input).await?;
    get_project_run_payload(&state.db, project_id, run_id).await.map(Json)
}

async fn list_project_flow_runs(State(state): State<AppState>, Path((project_id, flow_id)): Path<(i64, i64)>) -> Result<Json<Vec<FlowRun>>, AppError> {
    flow_by_project(&state.db, project_id, flow_id).await?;
    let runs = sqlx::query_as::<_, FlowRun>("SELECT r.id, r.flow_id, r.status, r.input_json, r.flow_snapshot_json, r.started_at, r.finished_at, r.duration_ms, r.error FROM flow_runs r JOIN api_flows f ON f.id = r.flow_id WHERE f.project_id = ? AND f.id = ? ORDER BY r.id DESC")
        .bind(project_id).bind(flow_id).fetch_all(&state.db).await?;
    Ok(Json(runs))
}

async fn get_project_flow_run(State(state): State<AppState>, Path((project_id, run_id)): Path<(i64, i64)>) -> Result<Json<Value>, AppError> {
    get_project_run_payload(&state.db, project_id, run_id).await.map(Json)
}

async fn flow_by_id(db: &SqlitePool, flow_id: i64) -> Result<ApiFlow, AppError> {
    Ok(sqlx::query_as::<_, ApiFlow>("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = ?").bind(flow_id).fetch_one(db).await?)
}

async fn flow_by_project(db: &SqlitePool, project_id: i64, flow_id: i64) -> Result<ApiFlow, AppError> {
    Ok(sqlx::query_as::<_, ApiFlow>("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = ? AND project_id = ?").bind(flow_id).bind(project_id).fetch_one(db).await?)
}

async fn get_run_payload(db: &SqlitePool, run_id: i64) -> Result<Value, AppError> {
    let run = sqlx::query_as::<_, FlowRun>("SELECT id, flow_id, status, input_json, flow_snapshot_json, started_at, finished_at, duration_ms, error FROM flow_runs WHERE id = ?").bind(run_id).fetch_one(db).await?;
    let nodes = sqlx::query_as::<_, FlowNodeRun>("SELECT id, run_id, node_id, node_type, status, input_json, output_json, variables_json, assertion_json, duration_ms, error, created_at FROM flow_node_runs WHERE run_id = ? ORDER BY id").bind(run_id).fetch_all(db).await?;
    Ok(json!({ "run": run, "nodes": nodes }))
}

async fn get_project_run_payload(db: &SqlitePool, project_id: i64, run_id: i64) -> Result<Value, AppError> {
    let run = sqlx::query_as::<_, FlowRun>("SELECT r.id, r.flow_id, r.status, r.input_json, r.flow_snapshot_json, r.started_at, r.finished_at, r.duration_ms, r.error FROM flow_runs r JOIN api_flows f ON f.id = r.flow_id WHERE r.id = ? AND f.project_id = ?")
        .bind(run_id).bind(project_id).fetch_one(db).await?;
    let nodes = sqlx::query_as::<_, FlowNodeRun>("SELECT n.id, n.run_id, n.node_id, n.node_type, n.status, n.input_json, n.output_json, n.variables_json, n.assertion_json, n.duration_ms, n.error, n.created_at FROM flow_node_runs n JOIN flow_runs r ON r.id = n.run_id JOIN api_flows f ON f.id = r.flow_id WHERE n.run_id = ? AND f.project_id = ? ORDER BY n.id")
        .bind(run_id).bind(project_id).fetch_all(db).await?;
    Ok(json!({ "run": run, "nodes": nodes }))
}

async fn source_by_id(db: &SqlitePool, id: i64) -> Result<SwaggerSource, AppError> {
    Ok(sqlx::query_as::<_, SwaggerSource>(
        "SELECT id, project_id, name, url, auth_header, credential_ref, enabled, weight, route_prefix, source_type, cache_policy, authenticator_type, authenticator_profile_id, sso_session_url, sso_token_url, sso_app_id, sso_session_account_field, sso_session_app_id_field, sso_session_code_json_path, sso_token_session_code_field, sso_token_app_id_field, sso_token_json_path, fail_count, last_heartbeat_at, last_heartbeat_status, last_fetched_at, cached_swagger_json, cached_at, last_fetch_status, last_fetch_error, created_at, updated_at FROM swagger_sources WHERE id = ?",
    )
    .bind(id)
    .fetch_one(db)
    .await?)
}

fn validate_http_url(value: &str) -> Result<(), AppError> {
    let parsed = Url::parse(value)
        .map_err(|_| AppError::InvalidInput("url must be a valid absolute URL".into()))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(AppError::InvalidInput("url must use http or https".into()));
    }
    Ok(())
}
