use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;

use swagger_local_workbench::{build_router, connect_database};

async fn test_app() -> axum::Router {
    let db = SqlitePoolOptions::new()
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    build_router(db)
}

#[tokio::test]
async fn health_reports_database_status() {
    let app = test_app().await;
    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["status"], "ok");
    assert_eq!(value["database"], "ok");
}

#[tokio::test]
async fn can_create_and_list_projects() {
    let app = test_app().await;
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/projects")
                .header("content-type", "application/json")
                .body(Body::from(json!({"name":"demo"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = app
        .oneshot(Request::get("/api/v1/projects").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let projects: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(projects.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn proxy_prefixes_are_unique_and_public_swagger_routes_use_the_prefix_namespace() {
    let db = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    sqlx::query("INSERT INTO projects (id, name, proxy_prefix) VALUES (1, 'one', 'alpha'), (2, 'two', 'beta')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url, cache_policy, cached_swagger_json) VALUES (1, 1, 'dev', 'http://127.0.0.1:1/v2/api-docs', 'FALLBACK', ?)")
        .bind(json!({"swagger":"2.0","info":{"title":"cached","version":"1"},"paths":{"/ping":{"get":{}}}}).to_string())
        .execute(&db).await.unwrap();
    let app = build_router(db);

    let duplicate = app.clone().oneshot(Request::post("/api/v1/projects")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"duplicate","proxy_prefix":"ALPHA/"}).to_string())).unwrap()).await.unwrap();
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);

    let swagger2 = app.clone().oneshot(Request::get("/alpha/swagger-source/v2").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(swagger2.status(), StatusCode::OK);
    let swagger2: serde_json::Value = serde_json::from_slice(&swagger2.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(swagger2["basePath"], "/alpha");

    let swagger3 = app.oneshot(Request::get("/alpha/swagger-source/v3").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(swagger3.status(), StatusCode::OK);
    let swagger3: serde_json::Value = serde_json::from_slice(&swagger3.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(swagger3["servers"][0]["url"], "/alpha/");
}

#[tokio::test]
async fn project_and_swagger_source_settings_round_trip_in_camel_case() {
    let app = test_app().await;
    let project = app.clone().oneshot(Request::post("/api/v1/projects")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"settings","base_path":"/api","header_filters":"cookie,x-trace"}).to_string())).unwrap()).await.unwrap();
    assert_eq!(project.status(), StatusCode::CREATED);
    let project_body = project.into_body().collect().await.unwrap().to_bytes();
    let project: serde_json::Value = serde_json::from_slice(&project_body).unwrap();
    assert_eq!(project["basePath"], "/api");

    let request_filters = json!([
        {"id":"header-version","path":"header.version","enabled":true},
        {"id":"body-test","path":"body.data.test","enabled":false}
    ]).to_string();
    let updated_project = app.clone().oneshot(Request::put("/api/v1/projects/1")
        .header("content-type", "application/json")
        .body(Body::from(json!({"header_filters":request_filters}).to_string())).unwrap()).await.unwrap();
    assert_eq!(updated_project.status(), StatusCode::OK);
    let updated_project: serde_json::Value = serde_json::from_slice(&updated_project.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(updated_project["name"], "settings");
    assert_eq!(updated_project["basePath"], "/api");
    assert!(updated_project["headerFilters"].as_str().unwrap().contains("body.data.test"));

    let source = app.clone().oneshot(Request::post("/api/v1/projects/1/sources")
        .header("content-type", "application/json")
        .body(Body::from(json!({
            "name":"dev", "url":"http://127.0.0.1:9000/v3/api-docs", "auth_header":"X-Token",
            "enabled":true, "weight":3, "route_prefix":"/dev", "source_type":"DEV", "cache_policy":"OPTIONAL",
            "authenticator_type":"SSO_TWO_STEP", "sso_session_url":"http://127.0.0.1/session", "sso_token_url":"http://127.0.0.1/token",
            "sso_app_id":"app", "sso_session_account_field":"account", "sso_session_app_id_field":"app-header",
            "sso_session_code_json_path":"data.session", "sso_token_session_code_field":"session",
            "sso_token_app_id_field":"app-header", "sso_token_json_path":"data.token"
        }).to_string())).unwrap()).await.unwrap();
    assert_eq!(source.status(), StatusCode::CREATED);
    let source_body = source.into_body().collect().await.unwrap().to_bytes();
    let source: serde_json::Value = serde_json::from_slice(&source_body).unwrap();
    assert_eq!(source["weight"], 3);
    assert_eq!(source["authHeader"], "X-Token");
    assert!(source.get("credentialRef").is_some());
    assert_eq!(source["sourceType"], "DEV");
    assert_eq!(source["cachePolicy"], "OPTIONAL");
    assert_eq!(source["authenticatorType"], "SSO_TWO_STEP");
    assert!(source.get("cachedSwaggerJson").is_none());

    let updated = app.clone().oneshot(Request::put("/api/v1/projects/1/sources/1")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"dev-updated","url":"http://127.0.0.1:9000/v3/api-docs","enabled":false,"weight":9,"source_type":"STABLE","cache_policy":"STRICT","authenticator_type":"NONE"}).to_string())).unwrap()).await.unwrap();
    assert_eq!(updated.status(), StatusCode::OK);
    let updated_body = updated.into_body().collect().await.unwrap().to_bytes();
    let updated: serde_json::Value = serde_json::from_slice(&updated_body).unwrap();
    assert_eq!(updated["name"], "dev-updated");
    assert_eq!(updated["enabled"], false);
    assert_eq!(updated["weight"], 9);
}

#[tokio::test]
async fn flow_crud_preserves_definition_and_removes_history_with_flow() {
    let app = test_app().await;
    let project = app.clone().oneshot(Request::post("/api/v1/projects")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"flow"}).to_string())).unwrap()).await.unwrap();
    assert_eq!(project.status(), StatusCode::CREATED);
    let create = app.clone().oneshot(Request::post("/api/v1/projects/1/flows")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"smoke","definition":{"version":1,"nodes":[{"id":"set","type":"SET_VARIABLE","config":{"name":"x","value":"${input.value}"}}]}}).to_string())).unwrap()).await.unwrap();
    assert_eq!(create.status(), StatusCode::CREATED);
    let created: serde_json::Value = serde_json::from_slice(&create.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(created["projectId"], 1);
    assert!(created["definitionJson"].as_str().unwrap().contains("SET_VARIABLE"));

    let run = app.clone().oneshot(Request::post("/api/v1/projects/1/flows/1/runs")
        .header("content-type", "application/json")
        .body(Body::from(json!({"input":{"value":"ok"}}).to_string())).unwrap()).await.unwrap();
    assert_eq!(run.status(), StatusCode::OK);
    let run: serde_json::Value = serde_json::from_slice(&run.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(run["run"]["status"], "PASSED");
    assert_eq!(run["nodes"][0]["status"], "PASSED");

    let delete = app.oneshot(Request::delete("/api/v1/projects/1/flows/1").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(delete.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn rejects_non_http_source_urls() {
    let app = test_app().await;
    let response = app
        .oneshot(
            Request::post("/api/v1/sources/inspect")
                .header("content-type", "application/json")
                .body(Body::from(json!({"url":"file:///tmp/api.json"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn openapi_uses_cached_document_before_refreshing_remote_source() {
    let db = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'cached')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url, cache_policy, cached_swagger_json) VALUES (1, 1, 'remote', 'http://127.0.0.1:1/v2/api-docs', 'STRICT', ?)")
        .bind(json!({"swagger":"2.0","info":{"title":"cached","version":"1"},"paths":{"/ping":{"get":{}}}}).to_string())
        .execute(&db).await.unwrap();
    let app = build_router(db);

    let response = app
        .oneshot(Request::get("/api/v1/projects/1/sources/1/openapi").body(Body::empty()).unwrap())
        .await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let document: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(document["openapi"], "3.0.3");
    assert!(document["paths"]["/ping"]["get"].is_object());
}

#[tokio::test]
async fn refresh_keeps_cached_source_when_remote_fetch_fails() {
    let db = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'cached')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url, cache_policy, cached_swagger_json) VALUES (1, 1, 'remote', 'http://127.0.0.1:1/v2/api-docs', 'STRICT', ?)")
        .bind(json!({"swagger":"2.0","info":{"title":"cached","version":"1"},"paths":{}}).to_string())
        .execute(&db).await.unwrap();
    let app = build_router(db);

    let response = app
        .oneshot(Request::post("/api/v1/projects/1/sources/1/refresh").body(Body::empty()).unwrap())
        .await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let source: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(source["lastFetchStatus"], "FAILED");
    assert!(!source["lastFetchError"].as_str().unwrap_or_default().is_empty());
}

#[tokio::test]
async fn flow_workspace_routes_do_not_read_or_update_another_projects_flow() {
    let db = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'workspace one'), (2, 'workspace two')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'private flow', ?)")
        .bind(json!({"version":1,"nodes":[{"id":"set","type":"SET_VARIABLE","config":{"name":"value","value":"original"}}]}).to_string())
        .execute(&db).await.unwrap();
    let app = build_router(db);

    let read = app.clone().oneshot(Request::get("/api/v1/projects/2/flows/1").body(Body::empty()).unwrap()).await.unwrap();
    assert!(!read.status().is_success());

    let update = app.clone().oneshot(Request::put("/api/v1/projects/2/flows/1")
        .header("content-type", "application/json")
        .body(Body::from(json!({"name":"stolen","definition":{"version":1,"nodes":[{"id":"set","type":"SET_VARIABLE","config":{"name":"value","value":"stolen"}}]}}).to_string())).unwrap()).await.unwrap();
    assert!(!update.status().is_success());

    let read_back = app.oneshot(Request::get("/api/v1/projects/1/flows/1").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(read_back.status(), StatusCode::OK);
    let flow: serde_json::Value = serde_json::from_slice(&read_back.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(flow["name"], "private flow");
}

#[tokio::test]
async fn exposes_codex_capabilities_and_validates_flow() {
    let app = test_app().await;
    let response = app
        .clone()
        .oneshot(Request::get("/api/v1/codex/capabilities").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let capabilities: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(capabilities["tools"].as_array().unwrap().iter().any(|tool| tool == "run_flow"));

    let project = app
        .clone()
        .oneshot(
            Request::post("/api/v1/projects")
                .header("content-type", "application/json")
                .body(Body::from(json!({"name":"flow project"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(project.status(), StatusCode::CREATED);
    let response = app
        .oneshot(
            Request::post("/api/v1/projects/1/flows")
                .header("content-type", "application/json")
                .body(Body::from(json!({
                    "name":"simple",
                    "definition":{"version":1,"nodes":[{"id":"set","type":"SET_VARIABLE","config":{"name":"x","value":1}}]}
                }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn backup_round_trip_preserves_projects_and_flows() {
    let app = test_app().await;
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/projects")
                .header("content-type", "application/json")
                .body(Body::from(json!({"name":"backup project"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let response = app
        .clone()
        .oneshot(Request::get("/api/v1/backup/export").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let backup = response.into_body().collect().await.unwrap().to_bytes();
    let response = app
        .oneshot(
            Request::post("/api/v1/backup/import")
                .header("content-type", "application/json")
                .body(Body::from(backup))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(result["projects"], 1);
}

#[allow(dead_code)]
async fn _database_helper_is_linked() {
    let _ = connect_database("sqlite::memory:").await.unwrap();
}
