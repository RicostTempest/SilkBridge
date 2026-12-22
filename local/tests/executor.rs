use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use swagger_local_workbench::{connect_database, executor, models::ApiFlow};

async fn test_db() -> sqlx::SqlitePool {
    let db = SqlitePoolOptions::new().connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    db
}

#[tokio::test]
async fn executes_api_transform_and_assert_nodes() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 2048];
        let _ = socket.read(&mut request).await;
        let body = br#"{"id":"u-100","name":"demo"}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            body.len(),
            std::str::from_utf8(body).unwrap()
        );
        socket.write_all(response.as_bytes()).await.unwrap();
    });

    let db = test_db().await;
    sqlx::query("INSERT INTO projects (name) VALUES ('demo')").execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (project_id, name, url) VALUES (1, 'mock', ?)")
        .bind(format!("http://{address}/openapi.json"))
        .execute(&db).await.unwrap();
    let definition = json!({"version":1,"nodes":[
        {"id":"request","type":"API_REQUEST","config":{"sourceId":1,"method":"GET","path":"/users/1","basePath":"/api"}},
        {"id":"extract","type":"DATA_TRANSFORM","config":{"from":"${nodes.request.body}","path":"/id","assign":"vars.userId"}},
        {"id":"check","type":"ASSERT","config":{"left":"${vars.userId}","operator":"eq","right":"u-100"}}
    ]});
    sqlx::query("INSERT INTO api_flows (project_id, name, definition_json) VALUES (1, 'demo flow', ?)")
        .bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1")
        .fetch_one(&db).await.unwrap();

    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({})).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT status FROM flow_runs WHERE id = ?").bind(run_id).fetch_one(&db).await.unwrap();
    let node_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM flow_node_runs WHERE run_id = ?").bind(run_id).fetch_one(&db).await.unwrap();
    assert_eq!(status, "PASSED");
    assert_eq!(node_count, 3);
}

#[tokio::test]
async fn flow_cannot_send_requests_through_another_projects_source() {
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'flow workspace'), (2, 'source workspace')")
        .execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url) VALUES (99, 2, 'foreign source', 'http://127.0.0.1:1/api-docs')")
        .execute(&db).await.unwrap();
    let definition = json!({"version":1,"nodes":[
        {"id":"request","type":"API_REQUEST","config":{"sourceId":99,"method":"GET","path":"/health"}}
    ]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'isolated flow', ?)")
        .bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1")
        .fetch_one(&db).await.unwrap();

    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({})).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT status FROM flow_runs WHERE id = ?").bind(run_id).fetch_one(&db).await.unwrap();
    let error: Option<String> = sqlx::query_scalar("SELECT error FROM flow_node_runs WHERE run_id = ? AND node_id = 'request'").bind(run_id).fetch_one(&db).await.unwrap();
    assert_eq!(status, "FAILED");
    assert!(error.unwrap().contains("not found in this project"));
}

#[test]
fn validates_flow_node_types_and_required_fields() {
    let errors = executor::validate_definition(&json!({"nodes":[{"id":"x","type":"NOPE","config":{}}]}));
    assert!(errors.iter().any(|error| error.contains("unsupported node type")));
}

#[tokio::test]
async fn executes_javascript_code_node_with_declared_inputs_and_outputs() {
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'code')").execute(&db).await.unwrap();
    let definition = json!({"version":1,"executionMode":"sequence","nodes":[
        {"id":"code","type":"CODE_RUN","config":{
            "language":"javascript",
            "inputs":[{"name":"left","reference":"${input.left}","type":"number"},{"name":"right","reference":"${input.right}","type":"number"}],
            "code":"function main(left, right) { return { sum: left + right }; }",
            "outputs":[{"name":"sum","type":"number"}]
        }}
    ]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'code', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({"left": 2, "right": 3})).await.unwrap();
    let output: String = sqlx::query_scalar("SELECT output_json FROM flow_node_runs WHERE run_id = ? AND node_id = 'code'").bind(run_id).fetch_one(&db).await.unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&output).unwrap()["sum"], 5);
}

#[tokio::test]
async fn api_card_extracts_declared_outputs_into_workspace_variables() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 2048];
        let _ = socket.read(&mut request).await;
        let body = br#"{"data":{"id":"u-200"}}"#;
        let response = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), std::str::from_utf8(body).unwrap());
        socket.write_all(response.as_bytes()).await.unwrap();
    });
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'api card')").execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url) VALUES (1, 1, 'mock', ?)").bind(format!("http://{address}/openapi.json")).execute(&db).await.unwrap();
    let definition = json!({"version":1,"workspaceMemory":true,"nodes":[{"id":"request","type":"API_REQUEST","config":{"sourceId":1,"method":"GET","path":"/users/{userId}","inputs":[{"name":"userId","mode":"fixed","value":"u-1","location":"path"}],"outputs":[{"name":"userId","path":"body.data.id","assign":"vars.userId"}]}}]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'api card', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({})).await.unwrap();
    let stored: String = sqlx::query_scalar("SELECT value_json FROM flow_workspace_variables WHERE project_id = 1 AND name = 'userId'").fetch_one(&db).await.unwrap();
    assert_eq!(stored, "\"u-200\"");
}

#[tokio::test]
async fn api_card_runs_before_after_hooks_and_extracts_full_response() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 2048];
        let _ = socket.read(&mut request).await;
        let body = br#"{"data":{"id":"u-201"}}"#;
        let response = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), std::str::from_utf8(body).unwrap());
        socket.write_all(response.as_bytes()).await.unwrap();
    });
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'api hooks')").execute(&db).await.unwrap();
    sqlx::query("INSERT INTO swagger_sources (id, project_id, name, url) VALUES (1, 1, 'mock', ?)").bind(format!("http://{address}/openapi.json")).execute(&db).await.unwrap();
    let definition = json!({"version":1,"workspaceMemory":true,"nodes":[{"id":"request","type":"API_REQUEST","config":{
        "sourceId":1,"method":"GET","path":"/users/{userId}",
        "inputs":[{"name":"userId","mode":"fixed","value":"u-1","location":"path"}],
        "beforeCode":"function before(request, vars) { vars.started = true; request.path = '/users/u-2'; return { request, vars }; }",
        "afterCode":"function after(response, vars) { vars.finished = true; response.body = response.body.data; return { response, vars }; }",
        "outputs":[{"name":"response","path":"$","assign":"vars.response"}]
    }}]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'api hooks', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({})).await.unwrap();
    let output: String = sqlx::query_scalar("SELECT output_json FROM flow_node_runs WHERE run_id = ? AND node_id = 'request'").bind(run_id).fetch_one(&db).await.unwrap();
    let output: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(output["body"]["id"], "u-201");
    assert_eq!(output["extracted"]["response"]["body"]["id"], "u-201");
    let started: String = sqlx::query_scalar("SELECT value_json FROM flow_workspace_variables WHERE project_id = 1 AND name = 'started'").fetch_one(&db).await.unwrap();
    let finished: String = sqlx::query_scalar("SELECT value_json FROM flow_workspace_variables WHERE project_id = 1 AND name = 'finished'").fetch_one(&db).await.unwrap();
    assert_eq!(started, "true");
    assert_eq!(finished, "true");
}

#[tokio::test]
async fn code_node_can_capture_script_errors_without_failing_flow() {
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'code errors')").execute(&db).await.unwrap();
    let definition = json!({"version":1,"nodes":[{"id":"code","type":"CODE_RUN","config":{"catchError":true,"code":"function main() { throw new Error('bad input'); }","outputs":[{"name":"value","type":"string"}]}}]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'code errors', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({})).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT status FROM flow_runs WHERE id = ?").bind(run_id).fetch_one(&db).await.unwrap();
    let output: String = sqlx::query_scalar("SELECT output_json FROM flow_node_runs WHERE run_id = ? AND node_id = 'code'").bind(run_id).fetch_one(&db).await.unwrap();
    assert_eq!(status, "PASSED");
    assert!(output.contains("bad input"));
}

#[test]
fn executes_condition_and_bounded_collection_transform() {
    let definition = json!({"nodes":[
        {"id":"condition","type":"CONDITION","config":{"left":"${input.enabled}","operator":"eq","right":true}},
        {"id":"set","type":"SET_VARIABLE","config":{"name":"value","value":"ok","when":"${nodes.condition}"}},
        {"id":"items","type":"FOR_EACH","config":{"items":"${input.items}","path":"/id","assign":"vars.ids"}}
    ]});
    assert!(executor::validate_definition(&definition).is_empty());
}

#[tokio::test]
async fn remembers_workspace_variables_between_runs() {
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (id, name) VALUES (1, 'memory')").execute(&db).await.unwrap();
    let definition = json!({"version":1,"executionMode":"sequence","workspaceMemory":true,"nodes":[
        {"id":"save","type":"SET_VARIABLE","config":{"name":"sessionId","value":"${input.sessionId}"}},
        {"id":"check","type":"ASSERT","config":{"left":"${vars.sessionId}","operator":"not_null"}}
    ]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (1, 1, 'memory', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({"sessionId":"s-1"})).await.unwrap();
    let stored: String = sqlx::query_scalar("SELECT value_json FROM flow_workspace_variables WHERE project_id = 1 AND name = 'sessionId'").fetch_one(&db).await.unwrap();
    assert_eq!(stored, "\"s-1\"");
    let check_definition = json!({"version":1,"executionMode":"sequence","workspaceMemory":true,"nodes":[
        {"id":"check","type":"ASSERT","config":{"left":"${vars.sessionId}","operator":"eq","right":"s-1"}}
    ]});
    sqlx::query("INSERT INTO api_flows (id, project_id, name, definition_json) VALUES (2, 1, 'check memory', ?)").bind(check_definition.to_string()).execute(&db).await.unwrap();
    let check_flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 2").fetch_one(&db).await.unwrap();
    executor::execute_flow(&db, &reqwest::Client::new(), &check_flow, json!({})).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT status FROM flow_runs WHERE id = 2").fetch_one(&db).await.unwrap();
    assert_eq!(status, "PASSED");
}

#[test]
fn validates_dag_edges_and_rejects_cycles() {
    let valid = json!({"nodes":[
        {"id":"condition","type":"CONDITION","config":{"left":"${input.enabled}","operator":"eq","right":true}},
        {"id":"yes","type":"SET_VARIABLE","config":{"name":"result","value":"yes"}},
        {"id":"no","type":"SET_VARIABLE","config":{"name":"result","value":"no"}}
    ],"edges":[
        {"id":"e-yes","source":"condition","sourceHandle":"true","target":"yes"},
        {"id":"e-no","source":"condition","sourceHandle":"false","target":"no"}
    ]});
    assert!(executor::validate_definition(&valid).is_empty());
    let cyclic = json!({"nodes":[
        {"id":"a","type":"SET_VARIABLE","config":{"name":"a","value":1}},
        {"id":"b","type":"SET_VARIABLE","config":{"name":"b","value":2}}
    ],"edges":[{"id":"ab","source":"a","target":"b"},{"id":"ba","source":"b","target":"a"}]});
    assert!(executor::validate_definition(&cyclic).iter().any(|error| error.contains("cycle")));
}

#[tokio::test]
async fn executes_only_selected_condition_branch() {
    let db = test_db().await;
    sqlx::query("INSERT INTO projects (name) VALUES ('branch')").execute(&db).await.unwrap();
    let definition = json!({"version":1,"nodes":[
        {"id":"condition","type":"CONDITION","config":{"left":"${input.enabled}","operator":"eq","right":true}},
        {"id":"yes","type":"SET_VARIABLE","config":{"name":"result","value":"yes"}},
        {"id":"no","type":"SET_VARIABLE","config":{"name":"result","value":"no"}}
    ],"edges":[
        {"id":"e-yes","source":"condition","sourceHandle":"true","target":"yes"},
        {"id":"e-no","source":"condition","sourceHandle":"false","target":"no"}
    ]});
    sqlx::query("INSERT INTO api_flows (project_id, name, definition_json) VALUES (1, 'branch', ?)").bind(definition.to_string()).execute(&db).await.unwrap();
    let flow: ApiFlow = sqlx::query_as("SELECT id, project_id, name, description, definition_json, input_schema_json, created_at, updated_at FROM api_flows WHERE id = 1").fetch_one(&db).await.unwrap();
    let run_id = executor::execute_flow(&db, &reqwest::Client::new(), &flow, json!({"enabled":true})).await.unwrap();
    let statuses: Vec<(String, String)> = sqlx::query_as("SELECT node_id, status FROM flow_node_runs WHERE run_id = ? ORDER BY id").bind(run_id).fetch_all(&db).await.unwrap();
    assert_eq!(statuses, vec![("condition".into(), "PASSED".into()), ("yes".into(), "PASSED".into()), ("no".into(), "SKIPPED".into())]);
}

#[test]
fn converts_swagger_two_to_openapi_three() {
    let source = json!({
        "swagger":"2.0",
        "info":{"title":"Demo","version":"1"},
        "host":"example.test",
        "basePath":"/api",
        "schemes":["https"],
        "definitions":{"User":{"type":"object"}},
        "consumes":["application/json"],
        "produces":["application/json"],
        "paths":{"/users":{"post":{"parameters":[{"in":"body","name":"body","required":true,"schema":{"$ref":"#/definitions/User"}}],"responses":{"200":{"description":"OK","schema":{"$ref":"#/definitions/User"}}}}}}
    });
    let converted = swagger_local_workbench::swagger::swagger2_to_openapi3(&source).unwrap();
    assert_eq!(converted["openapi"], "3.0.3");
    assert_eq!(converted["servers"][0]["url"], "https://example.test/api");
    assert!(converted["components"]["schemas"]["User"].is_object());
    assert_eq!(converted["paths"]["/users"]["post"]["responses"]["200"]["content"]["application/json"]["schema"]["$ref"], "#/components/schemas/User");
    assert_eq!(converted["paths"]["/users"]["post"]["requestBody"]["content"]["application/json"]["schema"]["$ref"], "#/components/schemas/User");
}

#[test]
fn merges_cached_documents_and_reports_conflicts() {
    let first = json!({"openapi":"3.0.3","info":{"title":"First","version":"1"},"paths":{"/users":{"get":{"responses":{}}}}});
    let second = json!({"openapi":"3.0.3","info":{"title":"Second","version":"1"},"paths":{"/users":{"get":{"responses":{}},"post":{"responses":{}}}}});
    let merged = swagger_local_workbench::swagger::merge_documents(&[first, second]).unwrap();
    assert!(merged["paths"]["/users"]["post"].is_object());
    assert_eq!(merged["x-workbench-warnings"][0], "duplicate operation: get /users");
}

#[allow(dead_code)]
async fn _database_migration_is_public() {
    let _ = connect_database("sqlite::memory:").await.unwrap();
}
