#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use axum::{body::Body, http::{Method, Request, StatusCode}, Router};
use serde::Deserialize;
use serde_json::Value;
use tauri::{Manager, State};
use tower::ServiceExt;

#[derive(Clone)]
struct DesktopState {
    router: Router,
}

#[derive(Debug, Deserialize)]
struct InvokeApiRequest {
    method: String,
    path: String,
    #[serde(default)]
    body: Option<Value>,
}

#[tauri::command]
async fn invoke_api(state: State<'_, DesktopState>, request: InvokeApiRequest) -> Result<Value, String> {
    let method: Method = request.method.parse().map_err(|error| format!("invalid HTTP method: {error}"))?;
    let uri = if request.path.starts_with('/') { request.path } else { format!("/{}", request.path) };
    let body = request.body.map(|value| Body::from(value.to_string())).unwrap_or_else(Body::empty);
    let request = Request::builder().method(method).uri(uri).header("content-type", "application/json").body(body).map_err(|error| format!("failed to build request: {error}"))?;
    let response = state.router.clone().oneshot(request).await.map_err(|error| format!("request failed: {error}"))?;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 32 * 1024 * 1024).await.map_err(|error| format!("failed to read response: {error}"))?;
    if status == StatusCode::NO_CONTENT || bytes.is_empty() { return Ok(Value::Null); }
    let value: Value = serde_json::from_slice(&bytes).map_err(|error| format!("invalid API response ({status}): {error}"))?;
    if !status.is_success() { return Err(value.get("error").and_then(Value::as_str).unwrap_or("API request failed").to_owned()); }
    Ok(value)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
            std::fs::create_dir_all(&data_dir)?;
            let database_path = data_dir.join("workbench.sqlite").to_string_lossy().replace('\\', "/");
            let database_url = format!("sqlite://{database_path}");
            let db = tauri::async_runtime::block_on(swagger_local_workbench::connect_database(&database_url))
                .map_err(|error| format!("failed to start local service: {error}"))?;
            let configured_port = tauri::async_runtime::block_on(swagger_local_workbench::configured_listen_port(&db));
            let router = swagger_local_workbench::build_router(db);
            app.manage(DesktopState { router: router.clone() });
            tauri::async_runtime::spawn(async move {
                let listener = match tokio::net::TcpListener::bind(("127.0.0.1", configured_port)).await {
                    Ok(listener) => listener,
                    Err(error) => { eprintln!("failed to bind local service: {error}"); return; }
                };
                let _ = axum::serve(listener, router).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![invoke_api])
        .run(tauri::generate_context!())
        .expect("error while running desktop application");
}
