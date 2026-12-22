use std::collections::HashMap;
use std::time::Duration;
use std::time::Instant;

use reqwest::{Client, Method};
use rquickjs::{Context, Runtime};
use serde_json::{json, Map, Value};
use sqlx::SqlitePool;
use url::Url;

use crate::{error::AppError, models::ApiFlow};

const SUPPORTED_NODES: [&str; 8] = ["API_REQUEST", "DATA_TRANSFORM", "SET_VARIABLE", "ASSERT", "CONDITION", "FOR_EACH", "TOOL", "CODE_RUN"];

pub fn validate_definition(definition: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(nodes) = definition.get("nodes").and_then(Value::as_array) else {
        errors.push("definition.nodes must be an array".into());
        return errors;
    };
    let mut ids = std::collections::HashSet::new();
    let sequential = definition.get("executionMode").and_then(Value::as_str) == Some("sequence");
    if sequential && definition.get("edges").and_then(Value::as_array).is_some_and(|edges| !edges.is_empty()) {
        errors.push("sequence flows must not contain graph edges".into());
    }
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
                for field in ["beforeCode", "afterCode", "before", "after"] {
                    if let Some(code) = config.and_then(|c| c.get(field)).and_then(Value::as_str) {
                        if code.len() > 256 * 1024 { errors.push(format!("node {id}: config.{field} exceeds 256 KiB")); }
                    }
                }
                for (field, required) in [("inputs", true), ("outputs", false)] {
                    let Some(items) = config.and_then(|c| c.get(field)) else { continue; };
                    let Some(items) = items.as_array() else { errors.push(format!("node {id}: config.{field} must be an array")); continue; };
                    if items.len() > 64 { errors.push(format!("node {id}: config.{field} supports at most 64 items")); }
                    for (index, item) in items.iter().enumerate() {
                        let Some(item) = item.as_object() else { errors.push(format!("node {id}: config.{field}[{index}] must be an object")); continue; };
                        if item.get("name").and_then(Value::as_str).is_none_or(|name| name.trim().is_empty()) { errors.push(format!("node {id}: config.{field}[{index}].name is required")); }
                        if required && item.get("mode").and_then(Value::as_str).is_some_and(|mode| mode == "reference") && item.get("reference").and_then(Value::as_str).is_none_or(|reference| reference.trim().is_empty()) { errors.push(format!("node {id}: config.inputs[{index}].reference is required")); }
                    }
                }
            }
            "TOOL" => {
                if config.and_then(|c| c.get("profileId")).and_then(Value::as_i64).filter(|id| *id > 0).is_none() { errors.push(format!("node {id}: config.profileId is required")); }
                if config.and_then(|c| c.get("input")).and_then(Value::as_object).is_none() { errors.push(format!("node {id}: config.input must be an object")); }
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
            "CODE_RUN" => {
                let language = config.and_then(|c| c.get("language").or_else(|| c.get("codeType"))).and_then(Value::as_str).unwrap_or("javascript");
                if !matches!(language, "javascript" | "js") { errors.push(format!("node {id}: only JavaScript code is supported")); }
                if config.and_then(|c| c.get("code")).and_then(Value::as_str).is_none_or(|code| code.trim().is_empty()) { errors.push(format!("node {id}: config.code is required")); }
                if config.and_then(|c| c.get("code")).and_then(Value::as_str).is_some_and(|code| code.len() > 256 * 1024) { errors.push(format!("node {id}: config.code exceeds 256 KiB")); }
                for (field, require_reference) in [("inputs", true), ("outputs", false)] {
                    let Some(items) = config.and_then(|c| c.get(field)) else { continue; };
                    let Some(items) = items.as_array() else { errors.push(format!("node {id}: config.{field} must be an array")); continue; };
                    if items.len() > 64 { errors.push(format!("node {id}: config.{field} supports at most 64 items")); }
                    let mut names = std::collections::HashSet::new();
                    for (index, item) in items.iter().enumerate() {
                        let Some(item) = item.as_object() else { errors.push(format!("node {id}: config.{field}[{index}] must be an object")); continue; };
                        let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
                        if name.is_empty() || !names.insert(name.to_string()) || !name.chars().all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '$') { errors.push(format!("node {id}: config.{field}[{index}].name must be a unique JavaScript identifier")); }
                        if require_reference && item.get("reference").or_else(|| item.get("ref")).and_then(Value::as_str).is_none_or(|reference| reference.trim().is_empty()) { errors.push(format!("node {id}: config.inputs[{index}].reference is required")); }
                    }
                }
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
    let remember = definition.get("workspaceMemory").and_then(Value::as_bool).unwrap_or(false);
    let mut vars = if remember { workspace_variables(db, flow.project_id).await? } else { Map::new() };
    let mut node_outputs: HashMap<String, Value> = HashMap::new();
    let nodes = definition.get("nodes").and_then(Value::as_array).expect("validated nodes");
    let graph_plan = graph_plan(&definition).ok().flatten();
    let node_by_id = nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str).map(|id| (id.to_owned(), node))).collect::<HashMap<_, _>>();
    let ordered_ids = graph_plan.unwrap_or_else(|| nodes.iter().filter_map(|node| node.get("id").and_then(Value::as_str).map(str::to_owned)).collect());
    let mut activated = std::collections::HashSet::new();

    for (node_index, node_id) in ordered_ids.iter().enumerate() {
        let node = node_by_id[node_id];
        let id = node["id"].as_str().unwrap_or_default().to_string();
        let node_type = node["type"].as_str().unwrap_or_default().to_string();
        let config = node.get("config").cloned().unwrap_or_else(|| json!({}));
        let started_node = Instant::now();
        if definition.get("edges").and_then(Value::as_array).is_some_and(|edges| edges.iter().any(|edge| edge.get("target").and_then(Value::as_str) == Some(id.as_str()))) && !activated.contains(&id) {
            insert_node_run(db, run_id, &id, &node_type, "SKIPPED", &config, None, &vars, Some("branch not selected"), started_node.elapsed().as_millis() as i64).await?;
            continue;
        }
        let resolved = resolve_value(&config, &input, &vars, &node_outputs);
        if let Ok(resolved) = &resolved {
            if resolved.get("when").is_some_and(|when| !when.as_bool().unwrap_or(false)) {
                insert_node_run(db, run_id, &id, &node_type, "SKIPPED", &config, None, &vars, None, started_node.elapsed().as_millis() as i64).await?;
                continue;
            }
        }
        let recorded_input = resolved.as_ref().unwrap_or(&config).clone();
        let result = match resolved {
            Ok(_) => execute_node(db, http, flow.project_id, &node_type, &config, &input, &vars, &node_outputs).await,
            Err(error) => Err(error),
        };
        let result = if node_type == "CODE_RUN" && config.get("catchError").and_then(Value::as_bool).unwrap_or(false) {
            match result {
                Ok(output) => Ok(output),
                Err(error) => Ok(json!({"error": error.to_string(), "success": false})),
            }
        } else { result };
        match result {
            Ok(mut output) => {
                // API hooks receive and may update the same workspace used by the
                // rest of the flow. Keep the workspace metadata internal to the
                // executor so it never leaks into the node's public response.
                let hook_workspace = if node_type == "API_REQUEST" {
                    output.get("__workspace").and_then(Value::as_object).cloned()
                } else { None };
                if let Some(workspace) = hook_workspace.as_ref() {
                    vars.extend(workspace.clone());
                    if let Some(object) = output.as_object_mut() { object.remove("__workspace"); }
                }
                if let Some(assign) = config.get("assign").and_then(Value::as_str) {
                    if ["DATA_TRANSFORM", "FOR_EACH", "TOOL", "API_REQUEST", "CODE_RUN"].contains(&node_type.as_str()) { assign_variable(&mut vars, assign, output.clone()); }
                }
                if node_type == "API_REQUEST" {
                    if let (Some(declarations), Some(extracted)) = (config.get("outputs").and_then(Value::as_array), output.get("extracted").and_then(Value::as_object)) {
                        for declaration in declarations {
                            let Some(declaration) = declaration.as_object() else { continue; };
                            let name = declaration.get("name").and_then(Value::as_str).unwrap_or_default();
                            let assign = declaration.get("assign").and_then(Value::as_str).unwrap_or_default();
                            if !name.is_empty() && !assign.trim().is_empty() { assign_variable(&mut vars, assign, extracted.get(name).cloned().unwrap_or(Value::Null)); }
                        }
                    }
                }
                if node_type == "SET_VARIABLE" {
                    if let Some(name) = config.get("name").and_then(Value::as_str) { assign_variable(&mut vars, name, output.clone()); }
                }
                if remember {
                    let assignment = if node_type == "SET_VARIABLE" { config.get("name") } else { config.get("assign") };
                    if let Some(name) = assignment.and_then(Value::as_str).filter(|name| !name.trim().is_empty()) {
                        sqlx::query("INSERT INTO flow_workspace_variables (project_id, name, value_json) VALUES (?, ?, ?) ON CONFLICT(project_id, name) DO UPDATE SET value_json = excluded.value_json, updated_at = CURRENT_TIMESTAMP")
                            .bind(flow.project_id).bind(name.trim_start_matches("vars.")).bind(output.to_string()).execute(db).await?;
                    }
                    if node_type == "API_REQUEST" {
                        if let (Some(declarations), Some(extracted)) = (config.get("outputs").and_then(Value::as_array), output.get("extracted").and_then(Value::as_object)) {
                            for declaration in declarations {
                                let Some(declaration) = declaration.as_object() else { continue; };
                                let name = declaration.get("name").and_then(Value::as_str).unwrap_or_default();
                                let assign = declaration.get("assign").and_then(Value::as_str).unwrap_or_default();
                                if !name.is_empty() && !assign.trim().is_empty() {
                                    sqlx::query("INSERT INTO flow_workspace_variables (project_id, name, value_json) VALUES (?, ?, ?) ON CONFLICT(project_id, name) DO UPDATE SET value_json = excluded.value_json, updated_at = CURRENT_TIMESTAMP")
                                        .bind(flow.project_id).bind(assign.trim_start_matches("vars.")).bind(extracted.get(name).cloned().unwrap_or(Value::Null).to_string()).execute(db).await?;
                                }
                            }
                        }
                        if let Some(workspace) = hook_workspace.as_ref() {
                            for (name, value) in workspace {
                                sqlx::query("INSERT INTO flow_workspace_variables (project_id, name, value_json) VALUES (?, ?, ?) ON CONFLICT(project_id, name) DO UPDATE SET value_json = excluded.value_json, updated_at = CURRENT_TIMESTAMP")
                                    .bind(flow.project_id).bind(name).bind(value.to_string()).execute(db).await?;
                            }
                        }
                    }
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
                insert_node_run(db, run_id, &id, &node_type, "PASSED", &recorded_input, Some(&output), &vars, None, started_node.elapsed().as_millis() as i64).await?;
            }
            Err(error) => {
                insert_node_run(db, run_id, &id, &node_type, "FAILED", &recorded_input, None, &vars, Some(&error.to_string()), started_node.elapsed().as_millis() as i64).await?;
                for pending_id in &ordered_ids[node_index + 1..] {
                    let pending = node_by_id[pending_id];
                    insert_node_run(db, run_id, pending_id, pending["type"].as_str().unwrap_or_default(), "SKIPPED", &pending["config"], None, &vars, Some("previous step failed"), 0).await?;
                }
                finish_run(db, run_id, "FAILED", started.elapsed().as_millis() as i64, Some(error.to_string())).await?;
                return Ok(run_id);
            }
        }
    }
    finish_run(db, run_id, "PASSED", started.elapsed().as_millis() as i64, None).await?;
    Ok(run_id)
}

pub async fn workspace_variables(db: &SqlitePool, project_id: i64) -> Result<Map<String, Value>, AppError> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT name, value_json FROM flow_workspace_variables WHERE project_id = ? ORDER BY name")
        .bind(project_id).fetch_all(db).await?;
    rows.into_iter().map(|(name, raw)| serde_json::from_str(&raw).map(|value| (name, value)).map_err(|error| AppError::Execution(error.to_string()))).collect()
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
        "TOOL" => {
            let profile = config.get("profileId").and_then(Value::as_i64).ok_or_else(|| AppError::Execution("profileId is required".into()))?;
            crate::authenticators::check_flow_binding(db, profile, config.get("profileBinding").and_then(Value::as_str)).await?;
            let value = resolve_value(config.get("input").unwrap_or(&json!({})), input, vars, outputs)?;
            let state = crate::state::AppState { db: db.clone(), http: http.clone() };
            crate::authenticators::execute_profile(&state, profile, value).await
        }
        "CODE_RUN" => execute_code(config, input, vars, outputs),
        "API_REQUEST" => execute_request(db, http, project_id, config, input, vars, outputs).await,
        _ => Err(AppError::Execution(format!("unsupported node type: {node_type}"))),
    }
}

fn execute_code(config: &Value, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Result<Value, AppError> {
    let code = config.get("code").and_then(Value::as_str).unwrap_or_default();
    if code.trim().is_empty() { return Err(AppError::Execution("CODE_RUN code is required".into())); }
    if code.len() > 256 * 1024 { return Err(AppError::Execution("CODE_RUN code cannot exceed 256 KiB".into())); }
    let declarations = config.get("inputs").and_then(Value::as_array).cloned().unwrap_or_default();
    if declarations.len() > 64 { return Err(AppError::Execution("CODE_RUN supports at most 64 inputs".into())); }
    let mut args = Vec::with_capacity(declarations.len());
    for declaration in declarations {
        let name = declaration.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.is_empty() { return Err(AppError::Execution("CODE_RUN input name is required".into())); }
        let reference = declaration.get("reference").or_else(|| declaration.get("ref")).and_then(Value::as_str).unwrap_or_default();
        let value = if reference.is_empty() { Value::Null } else { resolve_value(&Value::String(reference.to_owned()), input, vars, outputs)? };
        let data_type = declaration.get("type").and_then(Value::as_str).unwrap_or("any");
        if !matches!(data_type, "any" | "string" | "number" | "boolean" | "object" | "array") { return Err(AppError::Execution(format!("CODE_RUN input type is unsupported: {data_type}"))); }
        if !matches!(data_type, "any") && !value.is_null() && !matches!((data_type, &value), ("string", Value::String(_)) | ("number", Value::Number(_)) | ("boolean", Value::Bool(_)) | ("object", Value::Object(_)) | ("array", Value::Array(_))) {
            return Err(AppError::Execution(format!("CODE_RUN input {name} does not match type {data_type}")));
        }
        args.push(value);
    }
    let args_json = serde_json::to_string(&args).map_err(|error| AppError::Execution(format!("CODE_RUN input encoding failed: {error}")))?;
    let source = format!(
        "{}\nconst __silkbridge_args = JSON.parse(__silkbridge_input);\nJSON.stringify((() => {{ try {{ if (typeof main !== 'function') throw new Error('脚本必须声明 main 函数'); const __silkbridge_result = main(...__silkbridge_args); return __silkbridge_result === undefined ? {{}} : __silkbridge_result; }} catch (__silkbridge_error) {{ return {{ __silkbridge_error: String(__silkbridge_error && __silkbridge_error.message || __silkbridge_error) }}; }} }})())",
        code
    );
    let runtime = Runtime::new().map_err(|_| AppError::Execution("无法创建 JavaScript 运行时".into()))?;
    runtime.set_memory_limit(32 * 1024 * 1024);
    runtime.set_max_stack_size(512 * 1024);
    let deadline = Instant::now() + Duration::from_secs(2);
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime).map_err(|_| AppError::Execution("无法创建 JavaScript 上下文".into()))?;
    let raw = context.with(|ctx| -> Result<String, AppError> {
        ctx.globals().set("__silkbridge_input", args_json).map_err(|_| AppError::Execution("CODE_RUN 参数编码失败".into()))?;
        ctx.eval::<String, _>(source).map_err(|error| AppError::Execution(format!("脚本执行失败或超时，请检查 main 函数、参数和语法：{error}")))
    })?;
    if raw.len() > 1024 * 1024 { return Err(AppError::Execution("CODE_RUN 输出超过 1 MiB".into())); }
    let result: Value = serde_json::from_str(&raw).map_err(|_| AppError::Execution("CODE_RUN 必须返回可序列化的 JSON 对象".into()))?;
    if !result.is_object() { return Err(AppError::Execution("CODE_RUN main 必须返回对象".into())); }
    if let Some(error) = result.get("__silkbridge_error").and_then(Value::as_str) { return Err(AppError::Execution(format!("脚本执行失败：{error}"))); }
    let declared = config.get("outputs").and_then(Value::as_array).cloned().unwrap_or_default();
    if declared.is_empty() { return Ok(result); }
    let object = result.as_object().expect("validated object");
    let mut filtered = Map::new();
    for declaration in declared {
        let name = declaration.get("name").and_then(Value::as_str).unwrap_or_default();
        if !name.is_empty() { filtered.insert(name.to_owned(), object.get(name).cloned().unwrap_or(Value::Null)); }
    }
    Ok(Value::Object(filtered))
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
    let base = origin(&source.0).ok_or_else(|| AppError::Execution("registered source URL has no valid origin".into()))?;
    let base_path = config.get("basePath").and_then(Value::as_str).unwrap_or("");
    if base_path.split('/').any(|part| part == "..") || (!base_path.is_empty() && !base_path.starts_with('/')) {
        return Err(AppError::Execution("API_REQUEST basePath must be an absolute relative path without '..'".into()));
    }

    // Resolve the regular card configuration first, then let before() adjust the
    // request without requiring another flow node.
    let initial_path = resolve_value(config.get("path").unwrap_or(&Value::String("/".into())), input, vars, outputs)?.as_str().unwrap_or("/").to_string();
    let mut input_values = Vec::new();
    if let Some(inputs) = config.get("inputs").and_then(Value::as_array) {
        for item in inputs {
            let Some(item) = item.as_object() else { continue; };
            let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
            if name.is_empty() { continue; }
            let value = if item.get("mode").and_then(Value::as_str) == Some("fixed") {
                resolve_value(item.get("value").unwrap_or(&Value::Null), input, vars, outputs)?
            } else {
                resolve_value(&Value::String(item.get("reference").and_then(Value::as_str).unwrap_or_default().to_owned()), input, vars, outputs)?
            };
            input_values.push((name.to_owned(), item.get("location").and_then(Value::as_str).unwrap_or("query").to_owned(), value));
        }
    }
    let mut headers = Map::new();
    if let Some(config_headers) = config.get("headers").and_then(Value::as_object) {
        for (key, value) in config_headers { headers.insert(key.clone(), resolve_value(value, input, vars, outputs)?); }
    }
    let mut query = Map::new();
    if let Some(config_query) = config.get("query").and_then(Value::as_object) {
        for (key, value) in config_query { query.insert(key.clone(), resolve_value(value, input, vars, outputs)?); }
    }
    // Keep declared inputs separate from the base request maps. They are
    // applied after before() so a hook can change/remove an input cleanly.
    let body = config.get("body").map(|value| resolve_value(value, input, vars, outputs)).transpose()?.unwrap_or(Value::Null);
    let mut request_options = json!({
        "method": config.get("method").and_then(Value::as_str).unwrap_or("GET"),
        "path": initial_path,
        "headers": headers,
        "query": query,
        "body": body,
        "inputs": input_values.iter().map(|(name, location, value)| json!({"name": name, "location": location, "value": value})).collect::<Vec<_>>(),
    });
    let mut workspace = vars.clone();
    let mut hooks_used = false;
    if let Some(code) = config.get("beforeCode").or_else(|| config.get("before")).and_then(Value::as_str).filter(|code| !code.trim().is_empty()) {
        hooks_used = true;
        let result = execute_hook(code, "before", &[request_options.clone(), Value::Object(workspace.clone())])?;
        apply_hook_result(result, "request", &mut request_options, &mut workspace);
    }

    let path = request_options.get("path").and_then(Value::as_str).unwrap_or("/").to_string();
    if path.starts_with("//") || path.starts_with("http://") || path.starts_with("https://") || path.split('/').any(|part| part == "..") {
        return Err(AppError::Execution("API_REQUEST path must be a relative path on the registered source host".into()));
    }
    let mut request_path = if path.starts_with('/') { path } else { format!("/{path}") };
    let request_inputs = request_options.get("inputs").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut resolved_inputs = Vec::new();
    for item in request_inputs {
        let Some(item) = item.as_object() else { continue; };
        let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.is_empty() { continue; }
        resolved_inputs.push((name.to_owned(), item.get("location").and_then(Value::as_str).unwrap_or("query").to_owned(), item.get("value").cloned().unwrap_or(Value::Null)));
    }
    for (name, location, value) in &resolved_inputs {
        if location == "path" {
            let text = value_to_string(value);
            request_path = request_path.replace(&format!("{{{name}}}"), &text).replace(&format!(":{name}"), &text);
        }
    }
    let url = format!("{}{}{}", base.trim_end_matches('/'), base_path.trim_end_matches('/'), request_path);
    let method = request_options.get("method").and_then(Value::as_str).unwrap_or("GET").parse::<Method>().map_err(|_| AppError::Execution("invalid HTTP method".into()))?;
    let mut request = http.request(method, url);
    if let Some(reference) = source.2.as_deref() {
        let secret = crate::credentials::get_secret(reference)?;
        let header_name = source.1.as_deref().filter(|name| !name.trim().is_empty()).unwrap_or("Authorization");
        request = request.header(header_name, secret);
    }
    if let Some(headers) = request_options.get("headers").and_then(Value::as_object) {
        for (key, value) in headers { request = request.header(key, value_to_string(value)); }
    }
    if let Some(query) = request_options.get("query").and_then(Value::as_object) {
        for (key, value) in query { request = request.query(&[(key, value_to_string(value))]); }
    }
    let mut input_body = Map::new();
    for (name, location, value) in resolved_inputs {
        match location.as_str() {
            "path" => {}
            "header" => { request = request.header(name, value_to_string(&value)); }
            "body" => { input_body.insert(name, value); }
            _ => { request = request.query(&[(name, value_to_string(&value))]); }
        }
    }
    let request_body = request_options.get("body").cloned().unwrap_or(Value::Null);
    if !input_body.is_empty() {
        if let Some(mut object) = request_body.as_object().cloned() { object.extend(input_body); request = request.json(&Value::Object(object)); }
        else { request = request.json(&Value::Object(input_body)); }
    } else if !request_body.is_null() { request = request.json(&request_body); }

    let response = request.send().await.map_err(AppError::Request)?;
    let status = response.status().as_u16();
    let response_headers = response.headers().iter().filter_map(|(key, value)| value.to_str().ok().map(|value| (key.to_string(), Value::String(value.into())))).collect::<Map<_, _>>();
    let text = response.text().await.map_err(AppError::Request)?;
    let response_body = serde_json::from_str(&text).unwrap_or(Value::String(text));
    let mut output = json!({"status": status, "headers": response_headers, "body": response_body});
    if let Some(code) = config.get("afterCode").or_else(|| config.get("after")).and_then(Value::as_str).filter(|code| !code.trim().is_empty()) {
        hooks_used = true;
        let result = execute_hook(code, "after", &[output.clone(), Value::Object(workspace.clone())])?;
        apply_hook_result(result, "response", &mut output, &mut workspace);
    }
    if let Some(declarations) = config.get("outputs").and_then(Value::as_array) {
        let mut extracted = Map::new();
        for declaration in declarations {
            let Some(declaration) = declaration.as_object() else { continue; };
            let name = declaration.get("name").and_then(Value::as_str).unwrap_or_default();
            let path = declaration.get("path").and_then(Value::as_str).unwrap_or_default();
            if name.is_empty() { continue; }
            let value = if path.starts_with('/') { json_pointer(&output, path).cloned() } else { json_path(&output, path).cloned() };
            extracted.insert(name.to_owned(), value.unwrap_or(Value::Null));
        }
        output["extracted"] = Value::Object(extracted);
    }
    if status >= 400 { return Err(AppError::Execution(format!("API request returned HTTP {status}"))); }
    if hooks_used { output["__workspace"] = Value::Object(workspace); }
    Ok(output)
}

fn apply_hook_result(result: Value, key: &str, target: &mut Value, workspace: &mut Map<String, Value>) {
    let Some(object) = result.as_object() else { if !result.is_null() { *target = result; } return; };
    if let Some(vars) = object.get("vars").and_then(Value::as_object) { workspace.extend(vars.clone()); }
    if let Some(value) = object.get(key) { *target = value.clone(); }
    else if !object.contains_key("vars") { *target = result; }
}

fn execute_hook(code: &str, function_name: &str, args: &[Value]) -> Result<Value, AppError> {
    if code.len() > 256 * 1024 { return Err(AppError::Execution("API hook code cannot exceed 256 KiB".into())); }
    let args_json = serde_json::to_string(args).map_err(|error| AppError::Execution(format!("API hook input encoding failed: {error}")))?;
    let source = format!(
        "{}\nconst __silkbridge_args = JSON.parse(__silkbridge_input);\nJSON.stringify((() => {{ try {{ if (typeof {function_name} !== 'function') throw new Error('脚本必须声明 {function_name} 函数'); const __silkbridge_result = {function_name}(...__silkbridge_args); return __silkbridge_result === undefined ? null : __silkbridge_result; }} catch (__silkbridge_error) {{ return {{ __silkbridge_error: String(__silkbridge_error && __silkbridge_error.message || __silkbridge_error) }}; }} }})())",
        code
    );
    let runtime = Runtime::new().map_err(|_| AppError::Execution("无法创建 JavaScript 运行时".into()))?;
    runtime.set_memory_limit(32 * 1024 * 1024);
    runtime.set_max_stack_size(512 * 1024);
    let deadline = Instant::now() + Duration::from_secs(2);
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime).map_err(|_| AppError::Execution("无法创建 JavaScript 上下文".into()))?;
    let raw = context.with(|ctx| -> Result<String, AppError> {
        ctx.globals().set("__silkbridge_input", args_json).map_err(|_| AppError::Execution("API hook 参数编码失败".into()))?;
        ctx.eval::<String, _>(source).map_err(|error| AppError::Execution(format!("API hook 执行失败或超时，请检查 {function_name} 函数、参数和语法：{error}")))
    })?;
    if raw.len() > 1024 * 1024 { return Err(AppError::Execution("API hook 输出超过 1 MiB".into())); }
    let result: Value = serde_json::from_str(&raw).map_err(|_| AppError::Execution("API hook 必须返回可序列化的 JSON".into()))?;
    if let Some(error) = result.get("__silkbridge_error").and_then(Value::as_str) { return Err(AppError::Execution(format!("API hook 执行失败：{error}"))); }
    Ok(result)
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
        Value::String(text) if text.starts_with("${") && text.find('}') == Some(text.len() - 1) => required_reference(&text[2..text.len() - 1], input, vars, outputs),
        Value::String(text) => {
            let mut output = String::new();
            let mut rest = text.as_str();
            while let Some(start) = rest.find("${") {
                output.push_str(&rest[..start]);
                let token = &rest[start + 2..];
                let end = token.find('}').ok_or_else(|| AppError::Execution("unclosed variable reference".into()))?;
                output.push_str(&value_to_string(&required_reference(&token[..end], input, vars, outputs)?));
                rest = &token[end + 1..];
            }
            output.push_str(rest);
            Ok(Value::String(output))
        }
        Value::Array(items) => Ok(Value::Array(items.iter().map(|item| resolve_value(item, input, vars, outputs)).collect::<Result<_, _>>()?)),
        Value::Object(map) => Ok(Value::Object(map.iter().map(|(key, value)| Ok((key.clone(), resolve_value(value, input, vars, outputs)?))).collect::<Result<_, AppError>>()?)),
        _ => Ok(value.clone()),
    }
}

fn required_reference(reference: &str, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Result<Value, AppError> {
    resolve_reference(reference, input, vars, outputs).ok_or_else(|| AppError::Execution(format!("variable reference not found: ${{{reference}}}")))
}

fn resolve_reference(reference: &str, input: &Value, vars: &Map<String, Value>, outputs: &HashMap<String, Value>) -> Option<Value> {
    if reference == "input" { return Some(input.clone()); }
    if reference == "vars" { return Some(Value::Object(vars.clone())); }
    if let Some(path) = reference.strip_prefix("input.") { return json_path(input, path).cloned(); }
    if let Some(path) = reference.strip_prefix("vars.") { return json_path(&Value::Object(vars.clone()), path).cloned(); }
    if let Some(path) = reference.strip_prefix("nodes.") { let mut parts = path.splitn(2, '.'); let node = parts.next()?; return json_path(outputs.get(node)?, parts.next().unwrap_or_default()).cloned(); }
    None
}

fn json_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> { if path.is_empty() || path == "$" { return Some(value); } let path = path.strip_prefix("$.").unwrap_or(path); let pointer = format!("/{}", path.split('.').map(|part| part.replace('~', "~0").replace('/', "~1")).collect::<Vec<_>>().join("/")); json_pointer(value, &pointer) }
fn json_pointer<'a>(value: &'a Value, pointer: &str) -> Option<&'a Value> { value.pointer(pointer).or_else(|| pointer.strip_prefix("#").and_then(|p| value.pointer(p))) }
fn value_to_string(value: &Value) -> String { match value { Value::String(value) => value.clone(), Value::Null => String::new(), _ => value.to_string() } }
fn origin(value: &str) -> Option<String> { let parsed = Url::parse(value).ok()?; let host = parsed.host_str()?; let port = parsed.port().map(|port| format!(":{port}")).unwrap_or_default(); Some(format!("{}://{host}{port}", parsed.scheme())) }
