//! Importable local authenticators. Each invocation gets an isolated QuickJS context.
use axum::{extract::{Path, State}, http::StatusCode, Json};
use rquickjs::{Context, Function, Promise, Runtime};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sqlx::SqlitePool;
use std::{collections::HashSet, time::{Duration, Instant}};

use crate::{credentials, error::AppError, state::AppState};

pub const SSO_TEMPLATE: &str = include_str!("../plugins/sso-two-step.js");
const MAX_SCRIPT: usize = 256 * 1024;
const DEADLINE: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub api_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)] pub description: String,
    #[serde(default)] pub parameters: Vec<Parameter>,
    #[serde(default)] pub inputs: Vec<Parameter>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")] pub kind: String,
    #[serde(default)] pub required: bool,
    #[serde(default)] pub default: Option<Value>,
    #[serde(default)] pub description: String,
    #[serde(default = "default_configurable")] pub configurable: bool,
}
fn default_configurable() -> bool { true }

#[derive(Deserialize)]
pub struct ImportPlugin { pub script: String }
#[derive(Deserialize)]
pub struct PluginEnabled { pub enabled: bool }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProfile {
    pub plugin_id: String,
    pub name: String,
    pub params: Map<String, Value>,
    #[serde(default)] pub clear_secrets: Vec<String>,
}
#[derive(Default, Deserialize)]
pub struct RunProfile { #[serde(default = "empty_input")] pub input: Value }
fn empty_input() -> Value { json!({}) }

fn invalid(message: impl Into<String>) -> AppError { AppError::InvalidInput(message.into()) }
fn execution(message: impl Into<String>) -> AppError { AppError::Execution(message.into()) }

fn create_runtime(limit: Duration) -> Result<(Runtime, Context), AppError> {
    let runtime = Runtime::new().map_err(|_| execution("无法创建 JS 运行时"))?;
    runtime.set_memory_limit(32 * 1024 * 1024);
    runtime.set_max_stack_size(512 * 1024);
    let deadline = Instant::now() + limit;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime).map_err(|_| execution("无法创建 JS 上下文"))?;
    Ok((runtime, context))
}

fn script_source(script: &str) -> String {
    let trimmed = script.trim_start_matches('\u{feff}').trim_start();
    if let Some(rest) = trimmed.strip_prefix("export default ") {
        format!("globalThis.plugin = {rest}")
    } else { trimmed.to_owned() }
}

pub fn inspect_script(script: &str) -> Result<Manifest, AppError> {
    if script.is_empty() || script.len() > MAX_SCRIPT { return Err(invalid("插件代码须为 1–256 KiB")); }
    let (_runtime, context) = create_runtime(Duration::from_secs(1))?;
    let raw = context.with(|ctx| -> Result<String, AppError> {
        ctx.eval::<(), _>(script_source(script)).map_err(|_| invalid("JS 语法或初始化错误（导入时不提供网络能力）"))?;
        ctx.eval::<String, _>(r#"
            if (typeof plugin !== 'object' || typeof plugin.execute !== 'function')
                throw new Error('Missing plugin.execute');
            JSON.stringify({apiVersion:plugin.apiVersion, id:plugin.id, name:plugin.name,
                version:plugin.version, description:plugin.description || '', parameters:plugin.parameters || [], inputs:plugin.inputs || []});
        "#).map_err(|_| invalid("插件必须声明 plugin 和 execute 函数"))
    })?;
    let manifest: Manifest = serde_json::from_str(&raw).map_err(|_| invalid("插件元信息或参数声明格式不正确"))?;
    if manifest.api_version != 1 || !valid_key(&manifest.id) || manifest.name.trim().is_empty() || manifest.name.len() > 160 || manifest.version.is_empty() || manifest.version.len() > 80 {
        return Err(invalid("需要 apiVersion: 1、有效的 id、name 和 version"));
    }
    for declarations in [&manifest.parameters, &manifest.inputs] {
    let mut keys = HashSet::new();
    if declarations.len() > 64 { return Err(invalid("参数数量不能超过 64")); }
    for parameter in declarations {
        if !valid_key(&parameter.key) || !keys.insert(&parameter.key) || parameter.label.trim().is_empty() || !matches!(parameter.kind.as_str(), "string" | "number" | "boolean" | "secret") {
            return Err(invalid("参数 key 必须唯一，type 支持 string、number、boolean、secret"));
        }
        if let Some(value) = &parameter.default {
            if parameter.kind == "secret" || !valid_value(parameter, value) { return Err(invalid("参数默认值类型不正确，secret 不允许默认值")); }
        }
        if !parameter.configurable && parameter.default.is_none() { return Err(invalid("固定参数必须声明默认值")); }
    }
    }
    Ok(manifest)
}

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 80 && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !matches!(key, "__proto__" | "constructor" | "prototype")
}
fn valid_value(parameter: &Parameter, value: &Value) -> bool {
    match parameter.kind.as_str() { "string" | "secret" => value.is_string(), "number" => value.is_number(), "boolean" => value.is_boolean(), _ => false }
}
fn validate_params(manifest: &Manifest, params: &Map<String, Value>, stored: bool) -> Result<(), AppError> {
    validate_values(&manifest.parameters, params, stored)
}
fn validate_values(parameters: &[Parameter], params: &Map<String, Value>, stored: bool) -> Result<(), AppError> {
    for key in params.keys() {
        if !parameters.iter().any(|p| p.key == *key) { return Err(invalid(format!("未知参数: {key}"))); }
    }
    for p in parameters {
        let value = params.get(&p.key).or(p.default.as_ref());
        if !p.configurable && value != p.default.as_ref() { return Err(invalid(format!("插件固定参数不能修改: {}", p.label))); }
        if p.required && value.is_none_or(|v| v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty())) {
            return Err(invalid(format!("请填写参数: {}", p.label)));
        }
        if let Some(value) = value.filter(|v| !v.is_null()) {
            let valid_secret = stored && p.kind == "secret" && value.get("credentialRef").and_then(Value::as_str).is_some();
            if !valid_secret && !valid_value(p, value) { return Err(invalid(format!("参数类型不正确: {}", p.label))); }
        }
    }
    Ok(())
}

pub async fn list_plugins(State(state): State<AppState>) -> Result<Json<Vec<Value>>, AppError> {
    let rows: Vec<(String, String, String, bool)> = sqlx::query_as("SELECT manifest_json, script, updated_at, enabled FROM authenticator_plugins ORDER BY id").fetch_all(&state.db).await?;
    let mut result = Vec::new();
    for (manifest, script, updated, enabled) in rows {
        result.push(json!({"manifest":parse_json(&manifest)?,"script":script,"updatedAt":updated,"enabled":enabled}));
    }
    Ok(Json(result))
}
pub async fn template() -> Json<Value> { Json(json!({"script":SSO_TEMPLATE})) }
pub async fn import_plugin(State(state): State<AppState>, Json(input): Json<ImportPlugin>) -> Result<Json<Value>, AppError> {
    let script = input.script;
    let manifest = tokio::task::spawn_blocking(move || inspect_script(&script).map(|manifest| (manifest, script))).await.map_err(|_| execution("插件检查失败"))??;
    let (manifest, script) = manifest;
    // Serialize schema changes against profile writes. A hot replacement must not invalidate saved profiles.
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE authenticator_plugins SET enabled = enabled WHERE id = ?").bind(&manifest.id).execute(&mut *tx).await?;
    let params: Vec<String> = sqlx::query_scalar("SELECT params_json FROM authenticator_profiles WHERE plugin_id = ?").bind(&manifest.id).fetch_all(&mut *tx).await?;
    for value in params { validate_params(&manifest, &parse_params(&value)?, true)?; }
    sqlx::query("INSERT INTO authenticator_plugins (id,manifest_json,script) VALUES (?,?,?) ON CONFLICT(id) DO UPDATE SET manifest_json=excluded.manifest_json,script=excluded.script,updated_at=CURRENT_TIMESTAMP")
        .bind(&manifest.id).bind(json!(manifest).to_string()).bind(&script).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({"manifest":manifest})))
}
pub async fn set_enabled(State(state): State<AppState>, Path(id): Path<String>, Json(input): Json<PluginEnabled>) -> Result<StatusCode, AppError> {
    let changed = sqlx::query("UPDATE authenticator_plugins SET enabled=?,updated_at=CURRENT_TIMESTAMP WHERE id=?").bind(input.enabled).bind(id).execute(&state.db).await?;
    if changed.rows_affected() == 0 { return Err(invalid("插件不存在")); }
    Ok(StatusCode::NO_CONTENT)
}
pub async fn delete_plugin(State(state): State<AppState>, Path(id): Path<String>) -> Result<StatusCode, AppError> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM authenticator_profiles WHERE plugin_id=?").bind(&id).fetch_one(&state.db).await?;
    if count > 0 { return Err(invalid("请先删除该插件的参数方案，或使用停用功能")); }
    sqlx::query("DELETE FROM authenticator_plugins WHERE id=?").bind(id).execute(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn list_profiles(State(state): State<AppState>) -> Result<Json<Vec<Value>>, AppError> {
    let rows: Vec<(i64, String, String, String)> = sqlx::query_as("SELECT id,plugin_id,name,params_json FROM authenticator_profiles ORDER BY plugin_id,name,id").fetch_all(&state.db).await?;
    let mut result = Vec::new();
    for (id, plugin_id, name, params) in rows { result.push(profile_view(id, plugin_id, name, parse_params(&params)?)); }
    Ok(Json(result))
}
fn profile_view(id: i64, plugin_id: String, name: String, mut params: Map<String, Value>) -> Value {
    let secret_keys: Vec<String> = params.iter().filter(|(_,v)| v.get("credentialRef").is_some()).map(|(k,_)| k.clone()).collect();
    for key in &secret_keys { params.remove(key); }
    json!({"id":id,"pluginId":plugin_id,"name":name,"params":params,"secretKeys":secret_keys})
}
pub async fn create_profile(State(state): State<AppState>, Json(input): Json<SaveProfile>) -> Result<Json<Value>, AppError> { save_profile(&state.db, None, input).await.map(Json) }
pub async fn update_profile(State(state): State<AppState>, Path(id): Path<i64>, Json(input): Json<SaveProfile>) -> Result<Json<Value>, AppError> { save_profile(&state.db, Some(id), input).await.map(Json) }

async fn save_profile(db: &SqlitePool, id: Option<i64>, input: SaveProfile) -> Result<Value, AppError> {
    if input.name.trim().is_empty() || input.name.len() > 160 || json!(input.params).to_string().len() > 64 * 1024 { return Err(invalid("请填写有效方案名称；参数总大小不能超过 64 KiB")); }
    let mut tx = db.begin().await?;
    sqlx::query("UPDATE authenticator_plugins SET enabled=enabled WHERE id=?").bind(&input.plugin_id).execute(&mut *tx).await?;
    let manifest_json: String = sqlx::query_scalar("SELECT manifest_json FROM authenticator_plugins WHERE id=?").bind(&input.plugin_id).fetch_optional(&mut *tx).await?.ok_or_else(|| invalid("插件不存在"))?;
    let manifest: Manifest = serde_json::from_str(&manifest_json).map_err(|_| execution("插件元信息损坏"))?;
    let old: Option<(String,String)> = if let Some(id) = id { Some(sqlx::query_as("SELECT plugin_id,params_json FROM authenticator_profiles WHERE id=?").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(|| invalid("参数方案不存在"))?) } else { None };
    if old.as_ref().is_some_and(|(plugin,_)| plugin != &input.plugin_id) { return Err(invalid("已有方案不能更换插件，请新建方案")); }
    let previous = old.as_ref().map(|(_,raw)| parse_params(raw)).transpose()?.unwrap_or_default();
    let mut params = input.params;
    for p in &manifest.parameters {
        if p.kind == "secret" {
            if input.clear_secrets.contains(&p.key) { params.remove(&p.key); }
            else if params.get(&p.key).is_none_or(|v| v.as_str().is_some_and(str::is_empty)) {
                if let Some(old) = previous.get(&p.key) { params.insert(p.key.clone(), old.clone()); } else { params.remove(&p.key); }
            }
        } else if !params.contains_key(&p.key) {
            if let Some(default) = &p.default { params.insert(p.key.clone(), default.clone()); }
        }
    }
    // Clients cannot inject a credential reference; only previous stored values may contain one.
    for (key,value) in &params {
        if value.is_object() && previous.get(key) != Some(value) { return Err(invalid("参数不接受凭据引用对象")); }
    }
    validate_params(&manifest, &params, true)?;
    let mut new_refs: Vec<String> = Vec::new();
    for p in manifest.parameters.iter().filter(|p| p.kind == "secret") {
        if let Some(secret) = params.get(&p.key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned) {
            let reference = format!("auth-plugin:{}:{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos(), p.key);
            if let Err(error) = credentials::set_secret(&reference, &secret) {
                for reference in new_refs { let _ = credentials::delete_secret(&reference); }
                return Err(error);
            }
            new_refs.push(reference.clone());
            params.insert(p.key.clone(), json!({"credentialRef":reference}));
        }
    }
    let save = async {
        let id = if let Some(id) = id {
            sqlx::query("UPDATE authenticator_profiles SET name=?,params_json=?,updated_at=CURRENT_TIMESTAMP WHERE id=?").bind(input.name.trim()).bind(json!(params).to_string()).bind(id).execute(&mut *tx).await?;
            id
        } else {
            let binding_key = format!("profile-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
            sqlx::query("INSERT INTO authenticator_profiles (plugin_id,name,binding_key,params_json) VALUES (?,?,?,?)").bind(&input.plugin_id).bind(input.name.trim()).bind(binding_key).bind(json!(params).to_string()).execute(&mut *tx).await?.last_insert_rowid()
        };
        tx.commit().await?;
        Ok::<i64,AppError>(id)
    }.await;
    let id = match save { Ok(id) => id, Err(error) => { for reference in new_refs { let _ = credentials::delete_secret(&reference); } return Err(error); } };
    for (key, value) in previous { if params.get(&key) != Some(&value) { if let Some(reference) = value.get("credentialRef").and_then(Value::as_str) { let _ = credentials::delete_secret(reference); } } }
    Ok(profile_view(id, input.plugin_id, input.name.trim().to_owned(), params))
}

pub async fn delete_profile(State(state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, AppError> {
    let params: Option<String> = sqlx::query_scalar("SELECT params_json FROM authenticator_profiles WHERE id=?").bind(id).fetch_optional(&state.db).await?;
    let bound: i64 = sqlx::query_scalar("SELECT count(*) FROM swagger_sources WHERE authenticator_profile_id=?").bind(id).fetch_one(&state.db).await?;
    if bound > 0 { return Err(invalid("该方案已被环境使用，请先在环境管理中解除选择")); }
    let flows: Vec<String> = sqlx::query_scalar("SELECT definition_json FROM api_flows").fetch_all(&state.db).await?;
    for raw in flows {
        let definition = parse_json(&raw)?;
        if definition.get("nodes").and_then(Value::as_array).is_some_and(|nodes| nodes.iter().any(|node| node["type"] == "TOOL" && node["config"]["profileId"].as_i64() == Some(id))) {
            return Err(invalid("该方案已被工具流程节点使用，请先更换或删除节点"));
        }
    }
    sqlx::query("DELETE FROM authenticator_profiles WHERE id=?").bind(id).execute(&state.db).await?;
    if let Some(params) = params { for value in parse_params(&params)?.values() { if let Some(reference) = value.get("credentialRef").and_then(Value::as_str) { let _ = credentials::delete_secret(reference); } } }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn run_profile(State(state): State<AppState>, Path(id): Path<i64>, Json(input): Json<RunProfile>) -> Result<Json<Value>, AppError> {
    execute_profile(&state, id, input.input).await.map(Json)
}
pub async fn validate_binding(db: &SqlitePool, kind: Option<&str>, id: Option<i64>) -> Result<(), AppError> {
    if !matches!(kind.unwrap_or("NONE"), "NONE" | "SSO_TWO_STEP" | "JS_PLUGIN") { return Err(invalid("未知认证器类型")); }
    if kind == Some("JS_PLUGIN") {
        let id = id.ok_or_else(|| invalid("请选择认证器参数方案"))?;
        let exists: i64 = sqlx::query_scalar("SELECT count(*) FROM authenticator_profiles WHERE id=?").bind(id).fetch_one(db).await?;
        if exists == 0 { return Err(invalid("认证器参数方案不存在")); }
    } else if id.is_some() { return Err(invalid("参数方案只能用于 JS_PLUGIN 认证器")); }
    Ok(())
}
pub async fn execute_profile(state: &AppState, id: i64, mut input: Value) -> Result<Value, AppError> {
    let (script, manifest, raw, enabled): (String,String,String,bool) = sqlx::query_as("SELECT p.script,p.manifest_json,c.params_json,p.enabled FROM authenticator_profiles c JOIN authenticator_plugins p ON p.id=c.plugin_id WHERE c.id=?").bind(id).fetch_optional(&state.db).await?.ok_or_else(|| invalid("认证器参数方案不存在"))?;
    if !enabled { return Err(invalid("认证器插件已停用")); }
    let manifest: Manifest = serde_json::from_str(&manifest).map_err(|_| execution("插件元信息损坏"))?;
    let values = input.as_object_mut().ok_or_else(|| invalid("工具 input 必须是对象"))?;
    // Undeclared input remains available for existing v1 plugins; declared input is typed and required.
    if !manifest.inputs.is_empty() {
        for field in &manifest.inputs {
            if !values.contains_key(&field.key) {
                if let Some(default) = &field.default { values.insert(field.key.clone(), default.clone()); }
            }
        }
        validate_values(&manifest.inputs, values, false)?;
    }
    let mut params = parse_params(&raw)?;
    validate_params(&manifest, &params, true)?;
    for value in params.values_mut() {
        if let Some(reference) = value.get("credentialRef").and_then(Value::as_str) { *value = Value::String(credentials::get_secret(reference)?); }
    }
    execute_script(state.http.clone(), script, params, input).await
}

pub async fn execute_script(http: reqwest::Client, script: String, params: Map<String,Value>, input: Value) -> Result<Value, AppError> {
    if !input.is_object() || input.to_string().len() > 64 * 1024 { return Err(invalid("工具 input 必须是对象，且不能超过 64 KiB")); }
    let handle = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || {
        let (_runtime, context) = create_runtime(DEADLINE)?;
        let deadline = Instant::now() + DEADLINE;
        context.with(|ctx| -> Result<Value, AppError> {
            let requests = std::cell::Cell::new(0);
            let request = Function::new(ctx.clone(), move |raw: String| -> String {
                requests.set(requests.get() + 1);
                if requests.get() > 10 || Instant::now() >= deadline { return json!({"error":"认证器超过请求次数或运行时限"}).to_string(); }
                match handle.block_on(tokio::time::timeout(deadline.saturating_duration_since(Instant::now()), plugin_http(&http, &raw))) {
                    Ok(Ok(response)) => json!({"response":response}).to_string(),
                    _ => json!({"error":"认证请求失败（请检查 URL、网络或服务器响应）"}).to_string(),
                }
            }).map_err(|_| execution("无法注册网络方法"))?;
            ctx.globals().set("__authHttp", request).map_err(|_| execution("无法注册网络方法"))?;
            ctx.globals().set("__authInput", json!({"params":params,"input":input}).to_string()).map_err(|_| execution("参数编码失败"))?;
            ctx.eval::<(), _>(script_source(&script)).map_err(|_| execution("认证器 JS 初始化失败"))?;
            let promise: Promise = ctx.eval(r#"
                (async () => {
                    const input = JSON.parse(__authInput);
                    input.http = Object.freeze({request: async options => {
                        const result = JSON.parse(__authHttp(JSON.stringify(options)));
                        if (result.error) throw new Error(result.error);
                        return result.response;
                    }});
                    return JSON.stringify(await plugin.execute(input));
                })()
            "#).map_err(|_| execution("认证器执行失败"))?;
            // Do not return arbitrary JS exceptions: a plugin may throw secrets or response bodies.
            let raw: String = promise.finish().map_err(|_| execution("认证器执行失败或超时，请检查代码、参数和响应字段"))?;
            if raw.len() > 1024 * 1024 { return Err(execution("工具结果超过 1 MiB")); }
            let result = parse_json(&raw)?;
            if !result.is_object() { return Err(execution("工具 execute 必须返回对象")); }
            Ok(json!({"result":result}))
        })
    }).await.map_err(|_| execution("认证器运行任务失败"))?
}

async fn plugin_http(http: &reqwest::Client, raw: &str) -> Result<Value,AppError> {
    if raw.len() > 64 * 1024 { return Err(invalid("认证请求过大")); }
    let value = parse_json(raw)?;
    let url = value.get("url").and_then(Value::as_str).ok_or_else(|| invalid("缺少 URL"))?;
    let parsed = url::Url::parse(url).map_err(|_| invalid("URL 无效"))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() || !parsed.username().is_empty() || parsed.password().is_some() { return Err(invalid("只允许 HTTP/HTTPS URL，凭据应放入参数")); }
    let method = reqwest::Method::from_bytes(value.get("method").and_then(Value::as_str).unwrap_or("GET").as_bytes()).map_err(|_| invalid("HTTP method 无效"))?;
    let mut request = http.request(method, url).timeout(Duration::from_secs(10));
    if let Some(query) = value.get("query").and_then(Value::as_object) {
        let query: Vec<(String,String)> = query.iter().map(|(k,v)| (k.clone(), v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))).collect();
        request = request.query(&query);
    }
    if let Some(headers) = value.get("headers").and_then(Value::as_object) {
        for (key,value) in headers { request = request.header(key, value.as_str().ok_or_else(|| invalid("Header 必须为字符串"))?); }
    }
    if let Some(body) = value.get("body") { request = if let Some(text) = body.as_str() { request.body(text.to_owned()) } else { request.json(body) }; }
    let mut response = request.send().await?.error_for_status()?;
    let status = response.status().as_u16();
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? { if bytes.len() + chunk.len() > 1024 * 1024 { return Err(execution("认证响应超过 1 MiB")); } bytes.extend_from_slice(&chunk); }
    let text = String::from_utf8(bytes).map_err(|_| execution("认证响应不是 UTF-8"))?;
    Ok(json!({"status":status,"json":serde_json::from_str::<Value>(&text).unwrap_or(Value::Null),"text":text}))
}
fn parse_json(raw: &str) -> Result<Value,AppError> { serde_json::from_str(raw).map_err(|_| invalid("JSON 格式不正确")) }
fn parse_params(raw: &str) -> Result<Map<String,Value>,AppError> { serde_json::from_str(raw).map_err(|_| execution("参数数据损坏")) }

/// Seal tool bindings on save; restore resolves the stable key, never an unrelated numeric ID.
pub async fn bind_flow_tools(db: &SqlitePool, definition: &mut Value, restore: bool) -> Result<(), AppError> {
    if let Some(nodes) = definition.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes.iter_mut().filter(|node| node["type"] == "TOOL") {
            let config = node.get_mut("config").and_then(Value::as_object_mut).ok_or_else(|| invalid("工具节点缺少 config"))?;
            let (id, binding): (i64,String) = if restore {
                let key = config.get("profileBinding").and_then(Value::as_str).ok_or_else(|| invalid("备份中的工具节点缺少参数方案身份，请重新绑定"))?;
                sqlx::query_as("SELECT id,binding_key FROM authenticator_profiles WHERE binding_key=?").bind(key).fetch_optional(db).await?.ok_or_else(|| invalid("当前数据库不存在备份所需的工具参数方案；请先在原库中解绑工具节点或单独恢复本地数据库"))?
            } else {
                let id = config.get("profileId").and_then(Value::as_i64).ok_or_else(|| invalid("请选择工具参数方案"))?;
                sqlx::query_as("SELECT id,binding_key FROM authenticator_profiles WHERE id=?").bind(id).fetch_optional(db).await?.ok_or_else(|| invalid("工具参数方案不存在"))?
            };
            config.insert("profileId".into(),json!(id));
            config.insert("profileBinding".into(),json!(binding));
        }
    }
    Ok(())
}

pub async fn check_flow_binding(db: &SqlitePool, id: i64, key: Option<&str>) -> Result<(),AppError> {
    let stored: Option<String> = sqlx::query_scalar("SELECT binding_key FROM authenticator_profiles WHERE id=?").bind(id).fetch_optional(db).await?;
    if key.is_none() || stored.as_deref() != key { return Err(invalid("工具参数方案身份不匹配，请重新选择方案并保存流程")); }
    Ok(())
}

/// Install the first example once. User imports and hot replacements remain authoritative.
pub async fn seed_example(db: &SqlitePool) -> Result<(), AppError> {
    let manifest = inspect_script(SSO_TEMPLATE)?;
    sqlx::query("INSERT OR IGNORE INTO authenticator_plugins (id,manifest_json,script) VALUES (?,?,?)")
        .bind(&manifest.id).bind(json!(manifest).to_string()).bind(SSO_TEMPLATE).execute(db).await?;
    Ok(())
}

/// Adapt a generic result envelope to the existing TokenResolveResponse contract.
pub fn token_result(output: Value, account: &str, header: Option<String>) -> Result<Value, AppError> {
    let result = &output["result"];
    let token = result.get("token").and_then(Value::as_str).filter(|s| !s.trim().is_empty() && s.len() <= 64 * 1024 && !s.chars().any(|c| c == '\r' || c == '\n')).ok_or_else(|| execution("认证器必须返回非空 result.token"))?;
    let header = header.filter(|v| !v.trim().is_empty()).unwrap_or_else(|| result.get("tokenHeader").and_then(Value::as_str).unwrap_or("Authorization").to_owned());
    reqwest::header::HeaderName::from_bytes(header.as_bytes()).map_err(|_| execution("result.tokenHeader 无效"))?;
    Ok(json!({"result":result,"token":token,"tokenHeader":header,"account":account,"name":result.get("name").and_then(Value::as_str).unwrap_or(account),"mode":"AUTHENTICATOR","refreshedAt":chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()}))
}
