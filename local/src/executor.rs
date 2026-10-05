use std::collections::HashMap;
use std::time::Instant;

use reqwest::{Client, Method};
use serde_json::{json, Map, Value};
use sqlx::SqlitePool;
use url::Url;

use crate::{error::AppError, models::ApiFlow};

const SUPPORTED_NODES: [&str; 6] = ["API_REQUEST", "DATA_TRANSFORM", "SET_VARIABLE", "ASSERT", "CONDITION", "FOR_EACH"];

pub fn validate_definition(definition: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(nodes) = definition.get("nodes").and_then(Value::as_array) else {
        errors.push("definition.nodes must be an array".into());
        return errors;
    };
    let mut ids = std::collections::HashSet::new();
    for (index, node) in nodes.iter().enumerate() {
        let Some(object) = node.as_object() else {
            errors.push(format!("nodes[{index}] must be an object"));
            continue;
        };
        let id = object.get("id").and_then(Value::as_str).unwrap_or_default();
        if id.is_empty() { errors.push(format!("nodes[{index}].id is required")); }
        if !ids.insert(id.to_string()) { errors.push(format!("duplicate node id: {id}")); }
        let node_type = object.get("type").and_then(Value::as_str).unwrap_or_default();
        if !SUPPORTED_NODES.contains(&node_type) { errors.push(format!("unsupported node type: {node_type}")); }
        let config = object.get("config").and_then(Value::as_object);
        match node_type {
            "API_REQUEST" => {
                if config.and_then(|c| c.get("sourceId")).and_then(Value::as_i64).is_none() { errors.push(format!("node {id}: config.sourceId is required")); }
                if config.and_then(|c| c.get("path")).and_then(Value::as_str).is_none() { errors.push(format!("node {id}: config.path is required")); }
            }
            "DATA_TRANSFORM" => {
                if config.and_then(|c| c.get("from")).is_none() { errors.push(format!("node {id}: config.from is required")); }
                if config.and_then(|c| c.get("assign")).and_then(Value::as_str).is_none() { errors.push(format!("node {id}: config.assign is required")); }
            }
            "SET_VARIABLE" => {
                if config.and_then(|c| c.get("name")).and_then(Value::as_str).is_none() { errors.push(format!("node {id}: config.name is required")); }
                if config.and_then(|c| c.get("value")).is_none() { errors.push(format!("node {id}: config.value is required")); }
            }
            "ASSERT" => {
                if config.and_then(|c| c.get("left")).is_none() { errors.push(format!("node {id}: config.left is required")); }
                let op = config.and_then(|c| c.get("operator")).and_then(Value::as_str).unwrap_or_default();
                if !["eq", "ne", "not_null", "contains"].contains(&op) { errors.push(format!("node {id}: unsupported assertion operator: {op}")); }
            }
            "CONDITION" => {
                if config.and_then(|c| c.get("left")).is_none() { errors.push(format!("node {id}: config.left is required")); }
                let op = config.and_then(|c| c.get("operator")).and_then(Value::as_str).unwrap_or_default();
                if !["eq", "ne", "not_null", "contains"].contains(&op) { errors.push(format!("node {id}: unsupported condition operator: {op}")); }
            }
            "FOR_EACH" => {
                if config.and_then(|c| c.get("items")).is_none() { errors.push(format!("node {id}: config.items is required")); }
                if config.and_then(|c| c.get("assign")).and_then(Value::as_str).is_none() { errors.push(format!("node {id}: config.assign is required")); }
            }
            _ => {}
        }
    }
    errors.extend(graph_plan(definition).err().unwrap_or_default());
    errors
}

fn graph_plan(definition: &Value) -> Result<Option<Vec<String>>, Vec<String>> {
    let Some(edges) = definition.get("edges").and_then(Value::as_array) else {
        return Ok(None);
    };
    let nodes = definition.get("nodes").and_then(Value::as_array).ok_or_else(|| vec!["definition.nodes must be an array".into()])?;
    let node_types = nodes.iter().filter_map(|node| Some((node.get("id")?.as_str()?.to_owned(), node.get("type")?.as_str()?.to_owned()))).collect::<HashMap<_, _>>();
    let mut errors = Vec::new();
    let mut edge_ids = std::collections::HashSet::new();
    let mut adjacency: HashMap<String, Vec<String>> = HashMap::new();
    let mut indegree: HashMap<String, usize> = node_types.keys().map(|id| (id.clone(), 0)).collect();
    for (index, edge) in edges.iter().enumerate() {
        let Some(edge) = edge.as_object() else { errors.push(format!("edges[{index}] must be an object")); continue; };
        let id = edge.get("id").and_then(Value::as_str).unwrap_or_default();
        let source = edge.get("source").and_then(Value::as_str).unwrap_or_default();
        let target = edge.get("target").and_then(Value::as_str).unwrap_or_default();
        if id.is_empty() { errors.push(format!("edges[{index}].id is required")); }
        if !edge_ids.insert(id.to_owned()) { errors.push(format!("duplicate edge id: {id}")); }
        if !node_types.contains_key(source) { errors.push(format!("edge {id}: source node not found: {source}")); }
        if !node_types.contains_key(target) { errors.push(format!("edge {id}: target node not found: {target}")); }
        if source == target { errors.push(format!("edge {id}: self connections are not allowed")); }
        let handle = edge.get("sourceHandle").and_then(Value::as_str);
        if node_types.get(source).is_some_and(|kind| kind == "CONDITION") && ![Some("true"), Some("false")].contains(&handle) {
            errors.push(format!("edge {id}: CONDITION edges must use the true or false output"));
        }
        if node_types.get(source).is_some_and(|kind| kind != "CONDITION") && handle.is_some() {
            errors.push(format!("edge {id}: only CONDITION nodes support named outputs"));
        }
        if node_types.contains_key(source) && node_types.contains_key(target) && source != target {
            adjacency.entry(source.to_owned()).or_default().push(target.to_owned());
            *indegree.entry(target.to_owned()).or_default() += 1;
        }
    }
    if !errors.is_empty() { return Err(errors); }
    let ordered_ids = nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str).map(str::to_owned)).collect::<Vec<_>>();
    let mut plan = Vec::with_capacity(ordered_ids.len());
    let mut emitted = std::collections::HashSet::new();
    while plan.len() < ordered_ids.len() {
        let ready = ordered_ids.iter().find(|id| !emitted.contains(*id) && indegree.get(*id) == Some(&0));
        let Some(id) = ready.cloned() else { return Err(vec!["flow graph contains a cycle".into()]); };
        emitted.insert(id.clone());
        plan.push(id.clone());
        for target in adjacency.get(&id).into_iter().flatten() {
            if let Some(degree) = indegree.get_mut(target) { *degree -= 1; }
        }
    }
    Ok(Some(plan))
}

pub async fn execute_flow(
    db: &SqlitePool,
    http: &Client,
    flow: &ApiFlow,
    input: Value,
) -> Result<i64, AppError> {
    let definition: Value = serde_json::from_str(&flow.definition_json)
        .map_err(|error| AppError::Execution(format!("invalid saved flow JSON: {error}")))?;
    let errors = validate_definition(&definition);
    if !errors.is_empty() { return Err(AppError::InvalidInput(errors.join("; "))); }
    let started = Instant::now();
    let run = sqlx::query("INSERT INTO flow_runs (flow_id, status, input_json, flow_snapshot_json) VALUES (?, 'RUNNING', ?, ?)")
        .bind(flow.id)
        .bind(serde_json::to_string(&input).unwrap_or_else(|_| "null".into()))
        .bind(&flow.definition_json)
        .execute(db).await?;
    let run_id = run.last_insert_rowid();
    let mut vars: Map<String, Value> = Map::new();
    let mut node_outputs: HashMap<String, Value> = HashMap::new();
    let nodes = definition.get("nodes").and_then(Value::as_array).expect("validated nodes");
    let graph_plan = graph_plan(&definition).ok().flatten();
    let node_by_id = nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str).map(|id| (id.to_owned(), node))).collect::<HashMap<_, _>>();
    let ordered_ids = graph_plan.unwrap_or_else(|| nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str).map(str::to_owned)).collect());
    let mut activated = std::collections::HashSet::new();

    for node_id in ordered_ids {
        let node = node_by_id[&node_id];
        let id = node["id"].as_str().unwrap_or_default().to_string();
        let node_type = node["type"].as_str().unwrap_or_default().to_string();
        let config = node.get("config").cloned().unwrap_or_else(|| json!({}));
        let started_node = Instant::now();
        if definition.get("edges").and_then(Value::as_array).is_some_and(|edges| edges.iter().any(|edge| edge.get("target").and_then(Value::as_str) == Some(id.as_str()))) && !activated.contains(&id) {
            insert_node_run(db, run_id, &id, &node_type, "SKIPPED", &config, None, &vars, Some("branch not selected"), started_node.elapsed().as_millis() as i64).await?;
            continue;
        }
        if let Some(when) = config.get("when") {
            let should_run = resolve_value(when, &input, &vars, &node_outputs)?.as_bool().unwrap_or(false);
            if !should_run {
                insert_node_run(db, run_id, &id, &node_type, "SKIPPED", &config, None, &vars, None, started_node.elapsed().as_millis() as i64).await?;
                continue;
            }
        }
        let result = execute_node(db, http, flow.project_id, &node_type, &config, &input, &vars, &node_outputs).await;
        match result {
            Ok(output) => {
                if let Some(assign) = config.get("assign").and_then(Value::as_str) {
                    if node_type == "DATA_TRANSFORM" || node_type == "FOR_EACH" { assign_variable(&mut vars, assign, output.clone()); }
                }
                if node_type == "SET_VARIABLE" {
                    if let Some(name) = config.get("name").and_then(Value::as_str) { assign_variable(&mut vars, name, output.clone()); }
                }
                node_outputs.insert(id.clone(), output.clone());
                activated.insert(id.clone());
                if let Some(edges) = definition.get("edges").and_then(Value::as_array) {
                    for edge in edges.iter().filter(|edge| edge.get("source").and_then(Value::as_str) == Some(id.as_str())) {
                        let selected = match node_type.as_str() {
                            "CONDITION" => edge.get("sourceHandle").and_then(Value::as_str) == Some(if output.as_bool().unwrap_or(false) { "true" } else { "false" }),
                            _ => true,
                        };
                        if selected { if let Some(target) = edge.get("target").and_then(Value::as_str) { activated.insert(target.to_owned()); } }
                    }
                }
                insert_node_run(db, run_id, &id, &node_type, "PASSED", &config, Some(&output), &vars, None, started_node.elapsed().as_millis() as i64).await?;
            }
            Err(error) => {
                insert_node_run(db, run_id, &id, &node_type, "FAILED", &config, None, &vars, Some(&error.to_string()), started_node.elapsed().as_millis() as i64).await?;
                finish_run(db, run_id, "FAILED", started.elapsed().as_millis() as i64, Some(error.to_string())).await?;
                return Ok(run_id);
            }
        }
    }
    finish_run(db, run_id, "PASSED", started.elapsed().as_millis() as i64, None).await?;
    Ok(run_id)
}

async fn execute_node(
    db: &SqlitePool,
    http: &Client,
    project_id: i64,
    node_type: &str,
    config: &Value,
    input: &Value,
    vars: &Map<String, Value>,
    outputs: &HashMap<String, Value>,
) -> Result<Value, AppError> {
    match node_type {
        "SET_VARIABLE" => resolve_value(config.get("value").unwrap_or(&Value::Null), input, vars, outputs),
        "DATA_TRANSFORM" => {
            let mut value = resolve_value(config.get("from").unwrap_or(&Value::Null), input, vars, outputs)?;
            if let Some(path) = config.get("path").and_then(Value::as_str) { value = json_pointer(&value, path).cloned().unwrap_or(Value::Null); }
            match config.get("operation").and_then(Value::as_str).unwrap_or("identity") {
                "identity" => {}
                "count" => value = Value::Number(value.as_array().map_or(0, |items| items.len()).into()),
                "first" => value = value.as_array().and_then(|items| items.first()).cloned().unwrap_or(Value::Null),
                operation => return Err(AppError::Execution(format!("unsupported transform operation: {operation}"))),
            }
            Ok(value)
        }
        "ASSERT" => {
            let left = resolve_value(config.get("left").unwrap_or(&Value::Null), input, vars, outputs)?;
            let op = config.get("operator").and_then(Value::as_str).unwrap_or_default();
            let expected = config.get("right").map(|v| resolve_value(v, input, vars, outputs)).transpose()?;
            let passed = match op { "eq" => expected.as_ref() == Some(&left), "ne" => expected.as_ref() != Some(&left), "not_null" => !left.is_null(), "contains" => expected.as_ref().and_then(Value::as_str).and_then(|needle| left.as_str().map(|hay| hay.contains(needle))).unwrap_or(false), _ => false };
            if !passed { return Err(AppError::Execution(format!("assertion failed: left={left}, operator={op}, right={:?}", expected))); }
            Ok(json!({"passed": true, "left": left, "operator": op, "right": expected}))
        }
        "CONDITION" => {
            let left = resolve_value(config.get("left").unwrap_or(&Value::Null), input, vars, outputs)?;
            let op = config.get("operator").and_then(Value::as_str).unwrap_or_default();
            let right = config.get("right").map(|v| resolve_value(v, input, vars, outputs)).transpose()?;
            Ok(Value::Bool(compare_values(&left, op, right.as_ref())))
        }
        "FOR_EACH" => {
            let items = resolve_value(config.get("items").unwrap_or(&Value::Null), input, vars, outputs)?;
            let items = items.as_array().ok_or_else(|| AppError::Execution("FOR_EACH items must resolve to an array".into()))?;
            let path = config.get("path").and_then(Value::as_str);
            let result = items.iter().map(|item| path.and_then(|path| json_pointer(item, path)).cloned().unwrap_or_else(|| item.clone())).collect::<Vec<_>>();
            Ok(Value::Array(result))
        }
        "API_REQUEST" => execute_request(db, http, project_id, config, input, vars, outputs).await,
        _ => Err(AppError::Execution(format!("unsupported node type: {node_type}"))),
    }
}

fn compare_values(left: &Value, op: &str, right: Option<&Value>) -> bool {
    match op {
        "eq" => right == Some(left),
        "ne" => right != Some(left),
        "not_null" => !left.is_null(),
        "contains" => right.and_then(Value::as_str).and_then(|needle| left.as_str().map(|hay| hay.contains(needle))).unwrap_or(false),
        _ => false,
    }
}

async fn execute_request(db: &SqlitePool, http: &Client, project_id: i64, config: &Value, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Result<Value, AppError> {
    let source_id = config.get("sourceId").and_then(Value::as_i64).ok_or_else(|| AppError::Execution("sourceId is required".into()))?;
    let source: (String, Option<String>, Option<String>) = sqlx::query_as("SELECT url, auth_header, credential_ref FROM swagger_sources WHERE id = ? AND project_id = ? AND enabled = 1").bind(source_id).bind(project_id).fetch_optional(db).await?.ok_or_else(|| AppError::Execution(format!("enabled source not found in this project: {source_id}")))?;
    let source_url = source.0;
    let path = resolve_value(config.get("path").unwrap_or(&Value::String("/".into())), input, vars, outputs)?.as_str().unwrap_or("/").to_string();
    if path.starts_with("//") || path.starts_with("http://") || path.starts_with("https://") || path.split('/').any(|part| part == "..") {
        return Err(AppError::Execution("API_REQUEST path must be a relative path on the registered source host".into()));
    }
    let base = origin(&source_url).ok_or_else(|| AppError::Execution("registered source URL has no valid origin".into()))?;
    let base_path = config.get("basePath").and_then(Value::as_str).unwrap_or("");
    if base_path.split('/').any(|part| part == "..") || (!base_path.is_empty() && !base_path.starts_with('/')) {
        return Err(AppError::Execution("API_REQUEST basePath must be an absolute relative path without '..'".into()));
    }
    let request_path = if path.starts_with('/') { path } else { format!("/{path}") };
    let url = format!("{}{}{}", base.trim_end_matches('/'), base_path.trim_end_matches('/'), request_path);
    let method = config.get("method").and_then(Value::as_str).unwrap_or("GET").parse::<Method>().map_err(|_| AppError::Execution("invalid HTTP method".into()))?;
    let mut request = http.request(method, url);
    if let Some(reference) = source.2.as_deref() {
        let secret = crate::credentials::get_secret(reference)?;
        let header_name = source.1.as_deref().filter(|name| !name.trim().is_empty()).unwrap_or("Authorization");
        request = request.header(header_name, secret);
    }
    if let Some(headers) = config.get("headers").and_then(Value::as_object) { for (key, value) in headers { if let Some(value) = resolve_value(value, input, vars, outputs)?.as_str() { request = request.header(key, value); } } }
    if let Some(query) = config.get("query").and_then(Value::as_object) { for (key, value) in query { let value = resolve_value(value, input, vars, outputs)?; request = request.query(&[(key, value_to_string(&value))]); } }
    if let Some(body) = config.get("body") { let body = resolve_value(body, input, vars, outputs)?; if !body.is_null() { request = request.json(&body); } }
    let response = request.send().await.map_err(AppError::Request)?;
    let status = response.status().as_u16();
    let headers = response.headers().iter().filter_map(|(key, value)| value.to_str().ok().map(|value| (key.to_string(), Value::String(value.into())))).collect::<Map<_, _>>();
    let text = response.text().await.map_err(AppError::Request)?;
    let body = serde_json::from_str(&text).unwrap_or(Value::String(text));
    let output = json!({"status": status, "headers": headers, "body": body});
    if status >= 400 { return Err(AppError::Execution(format!("API request returned HTTP {status}"))); }
    Ok(output)
}

async fn insert_node_run(db: &SqlitePool, run_id: i64, node_id: &str, node_type: &str, status: &str, input: &Value, output: Option<&Value>, vars: &Map<String, Value>, error: Option<&str>, duration_ms: i64) -> Result<(), AppError> {
    sqlx::query("INSERT INTO flow_node_runs (run_id, node_id, node_type, status, input_json, output_json, variables_json, duration_ms, error) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(run_id).bind(node_id).bind(node_type).bind(status)
        .bind(serde_json::to_string(input).ok())
        .bind(output.and_then(|v| serde_json::to_string(v).ok()))
        .bind(serde_json::to_string(vars).ok()).bind(duration_ms).bind(error)
        .execute(db).await?;
    Ok(())
}

async fn finish_run(db: &SqlitePool, run_id: i64, status: &str, duration_ms: i64, error: Option<String>) -> Result<(), AppError> {
    sqlx::query("UPDATE flow_runs SET status = ?, finished_at = CURRENT_TIMESTAMP, duration_ms = ?, error = ? WHERE id = ?").bind(status).bind(duration_ms).bind(error).bind(run_id).execute(db).await?;
    Ok(())
}

fn assign_variable(vars: &mut Map<String, Value>, name: &str, value: Value) { vars.insert(name.trim_start_matches("vars.").to_string(), value); }

fn resolve_value(value: &Value, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Result<Value, AppError> {
    match value {
        Value::String(text) if text.starts_with("${") && text.ends_with('}') => Ok(resolve_reference(&text[2..text.len() - 1], input, vars, outputs).unwrap_or(Value::Null)),
        Value::String(text) => { let mut output = text.clone(); for token in find_tokens(text) { let replacement = value_to_string(&resolve_reference(&token, input, vars, outputs).unwrap_or(Value::Null)); output = output.replace(&format!("${{{token}}}"), &replacement); } Ok(Value::String(output)) }
        Value::Array(items) => Ok(Value::Array(items.iter().map(|item| resolve_value(item, input, vars, outputs)).collect::<Result<_, _>>()?)),
        Value::Object(map) => Ok(Value::Object(map.iter().map(|(key, value)| Ok((key.clone(), resolve_value(value, input, vars, outputs)?))).collect::<Result<_, AppError>>()?)),
        _ => Ok(value.clone()),
    }
}

fn resolve_reference(reference: &str, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Option<Value> {
    if let Some(path) = reference.strip_prefix("input.") { return json_path(input, path).cloned(); }
    if let Some(path) = reference.strip_prefix("vars.") { return json_path(&Value::Object(vars.clone()), path).cloned(); }
    if let Some(path) = reference.strip_prefix("nodes.") { let mut parts = path.splitn(2, '.'); let node = parts.next()?; return json_path(outputs.get(node)?, parts.next().unwrap_or_default()).cloned(); }
    None
}

fn json_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> { if path.is_empty() { return Some(value); } let pointer = format!("/{}", path.split('.').map(|part| part.replace('~', "~0").replace('/', "~1")).collect::<Vec<_>>().join("/")); json_pointer(value, &pointer) }
fn json_pointer<'a>(value: &'a Value, pointer: &str) -> Option<&'a Value> { value.pointer(pointer).or_else(|| pointer.strip_prefix("#").and_then(|p| value.pointer(p))) }
fn find_tokens(value: &str) -> Vec<String> { value.match_indices("${").filter_map(|(start, _)| value[start + 2..].find('}').map(|end| value[start + 2..start + 2 + end].to_string())).collect() }
fn value_to_string(value: &Value) -> String { match value { Value::String(value) => value.clone(), Value::Null => String::new(), _ => value.to_string() } }
fn origin(value: &str) -> Option<String> { let parsed = Url::parse(value).ok()?; let host = parsed.host_str()?; let port = parsed.port().map(|port| format!(":{port}")).unwrap_or_default(); Some(format!("{}://{host}{port}", parsed.scheme())) }
