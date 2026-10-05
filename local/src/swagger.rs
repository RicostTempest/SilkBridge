use serde_json::{json, Map, Value};

use crate::error::AppError;

pub fn inspect_definition(url: String, definition: &Value) -> Result<crate::models::SwaggerInspection, AppError> {
    let (format, version) = if definition.get("openapi").is_some() {
        ("openapi", definition.get("openapi").and_then(Value::as_str))
    } else if definition.get("swagger").is_some() {
        ("swagger", definition.get("swagger").and_then(Value::as_str))
    } else {
        return Err(AppError::InvalidInput("response is not Swagger/OpenAPI JSON".into()));
    };
    let path_count = definition.get("paths").and_then(Value::as_object).map_or(0, Map::len);
    Ok(crate::models::SwaggerInspection {
        url,
        format: format.to_string(),
        title: definition.pointer("/info/title").and_then(Value::as_str).map(str::to_owned),
        version: version.map(str::to_owned),
        path_count,
    })
}

/// Convert the stable Swagger 2 fields used by the workbench to an OpenAPI 3 shape.
/// Unsupported vendor extensions are kept in the original document so conversion is loss-minimizing.
pub fn swagger2_to_openapi3(source: &Value) -> Result<Value, AppError> {
    if source.get("openapi").is_some() {
        return Ok(source.clone());
    }
    if source.get("swagger").and_then(Value::as_str) != Some("2.0") {
        return Err(AppError::InvalidInput("only Swagger 2.0 or OpenAPI 3 documents are supported".into()));
    }
    let mut output = source.as_object().cloned().unwrap_or_default();
    output.insert("openapi".into(), Value::String("3.0.3".into()));
    output.remove("swagger");
    output.remove("host");
    output.remove("basePath");
    output.remove("schemes");

    if let (Some(host), Some(base_path)) = (source.get("host").and_then(Value::as_str), source.get("basePath").and_then(Value::as_str)) {
        let scheme = source.get("schemes").and_then(Value::as_array).and_then(|v| v.first()).and_then(Value::as_str).unwrap_or("http");
        output.insert("servers".into(), json!([{ "url": format!("{scheme}://{host}{base_path}") }]));
    }
    if let Some(definitions) = output.remove("definitions") {
        output.entry("components").or_insert_with(|| json!({}));
        if let Some(components) = output.get_mut("components").and_then(Value::as_object_mut) {
            components.insert("schemas".into(), definitions);
        }
    }
    if let Some(security) = output.remove("securityDefinitions") {
        output.entry("components").or_insert_with(|| json!({}));
        if let Some(components) = output.get_mut("components").and_then(Value::as_object_mut) {
            components.insert("securitySchemes".into(), security);
        }
    }
    let mut result = Value::Object(output);
    rewrite_refs(&mut result);
    convert_swagger2_operations(&mut result, source);
    Ok(result)
}

fn convert_swagger2_operations(document: &mut Value, source: &Value) {
    let root_consumes = source.get("consumes").and_then(Value::as_array).cloned().unwrap_or_default();
    let root_produces = source.get("produces").and_then(Value::as_array).cloned().unwrap_or_default();
    let Some(paths) = document.get_mut("paths").and_then(Value::as_object_mut) else { return; };
    for path in paths.values_mut() {
        let Some(path_item) = path.as_object_mut() else { continue; };
        for (method, operation) in path_item.iter_mut() {
            if !["get", "put", "post", "delete", "options", "head", "patch", "trace"].contains(&method.as_str()) { continue; }
            let Some(operation) = operation.as_object_mut() else { continue; };
            let consumes = operation.get("consumes").and_then(Value::as_array).cloned().filter(|items| !items.is_empty()).unwrap_or_else(|| root_consumes.clone());
            let produces = operation.get("produces").and_then(Value::as_array).cloned().filter(|items| !items.is_empty()).unwrap_or_else(|| root_produces.clone());
            operation.remove("consumes");
            operation.remove("produces");

            if let Some(parameters) = operation.get_mut("parameters").and_then(Value::as_array_mut) {
                let mut request_body = None;
                parameters.retain(|parameter| {
                    let Some(parameter) = parameter.as_object() else { return true; };
                    if parameter.get("in").and_then(Value::as_str) != Some("body") { return true; }
                    let schema = parameter.get("schema").cloned().unwrap_or_else(|| json!({}));
                    let media_types = nonempty_strings(&consumes, "application/json");
                    let content = media_types.into_iter().map(|media_type| (media_type, json!({"schema":schema}))).collect::<Map<_, _>>();
                    request_body = Some(json!({
                        "description": parameter.get("description"),
                        "required": parameter.get("required").and_then(Value::as_bool).unwrap_or(false),
                        "content": content
                    }));
                    false
                });
                if let Some(request_body) = request_body { operation.insert("requestBody".into(), request_body); }
            }

            if let Some(responses) = operation.get_mut("responses").and_then(Value::as_object_mut) {
                for response in responses.values_mut() {
                    let Some(response) = response.as_object_mut() else { continue; };
                    if let Some(schema) = response.remove("schema") {
                        let media_types = nonempty_strings(&produces, "application/json");
                        let mut content = Map::new();
                        for media_type in media_types {
                            content.insert(media_type, json!({"schema":schema}));
                        }
                        if let Some(Value::Object(examples)) = response.remove("examples") {
                            for (media_type, example) in examples {
                                content.entry(media_type).and_modify(|item| item["example"] = example.clone()).or_insert_with(|| json!({"example":example}));
                            }
                        }
                        response.insert("content".into(), Value::Object(content));
                    }
                    if let Some(Value::Object(headers)) = response.get_mut("headers") {
                        for header in headers.values_mut() {
                            if let Some(header) = header.as_object_mut() {
                                if !header.contains_key("schema") {
                                    let mut schema = Map::new();
                                    for key in ["type", "format", "items", "enum", "default", "minimum", "maximum", "minLength", "maxLength", "pattern"] {
                                        if let Some(value) = header.remove(key) { schema.insert(key.to_owned(), value); }
                                    }
                                    header.insert("schema".into(), Value::Object(schema));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn nonempty_strings(values: &[Value], fallback: &str) -> Vec<String> {
    let values = values.iter().filter_map(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    if values.is_empty() { vec![fallback.to_owned()] } else { values }
}

pub fn merge_documents(documents: &[Value]) -> Result<Value, AppError> {
    let mut merged = json!({"openapi":"3.0.3","info":{"title":"Local API Workbench","version":"1.0.0"},"paths":{},"components":{"schemas":{},"securitySchemes":{}}});
    let mut warnings = Vec::new();
    for document in documents {
        let converted = swagger2_to_openapi3(document)?;
        if let Some(info) = converted.get("info") { if merged["info"]["title"] == "Local API Workbench" { merged["info"] = info.clone(); } }
        if let Some(servers) = converted.get("servers") { if merged.get("servers").is_none() { merged["servers"] = servers.clone(); } }
        if let Some(paths) = converted.get("paths").and_then(Value::as_object) {
            let target = merged["paths"].as_object_mut().expect("paths initialized");
            for (path, operations) in paths {
                let Some(operations) = operations.as_object() else { continue; };
                let entry = target.entry(path.clone()).or_insert_with(|| json!({}));
                let Some(entry) = entry.as_object_mut() else { continue; };
                for (method, operation) in operations {
                    if entry.contains_key(method) { warnings.push(format!("duplicate operation: {method} {path}")); } else { entry.insert(method.clone(), operation.clone()); }
                }
            }
        }
        if let Some(components) = converted.get("components").and_then(Value::as_object) {
            let target = merged["components"].as_object_mut().expect("components initialized");
            for (kind, values) in components {
                let target_values = target.entry(kind.clone()).or_insert_with(|| json!({}));
                if let (Some(target_values), Some(values)) = (target_values.as_object_mut(), values.as_object()) {
                    for (name, value) in values {
                        if target_values.contains_key(name) { warnings.push(format!("duplicate component: {kind}/{name}")); } else { target_values.insert(name.clone(), value.clone()); }
                    }
                }
            }
        }
    }
    merged["x-workbench-warnings"] = Value::Array(warnings.into_iter().map(Value::String).collect());
    Ok(merged)
}

pub fn prefix_paths(document: &mut Value, prefix: &str) {
    let prefix = prefix.trim_matches('/');
    if prefix.is_empty() { return; }
    let Some(paths) = document.get_mut("paths").and_then(Value::as_object_mut) else { return; };
    let old = std::mem::take(paths);
    for (path, operations) in old {
        let path = format!("/{prefix}/{}", path.trim_start_matches('/'));
        paths.insert(path, operations);
    }
}

fn rewrite_refs(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reference)) = map.get_mut("$ref") {
                *reference = reference.replace("#/definitions/", "#/components/schemas/");
            }
            for child in map.values_mut() { rewrite_refs(child); }
        }
        Value::Array(items) => for child in items { rewrite_refs(child); },
        _ => {}
    }
}
