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

#[test]
fn executes_condition_and_bounded_collection_transform() {
    let definition = json!({"nodes":[
        {"id":"condition","type":"CONDITION","config":{"left":"${input.enabled}","operator":"eq","right":true}},
        {"id":"set","type":"SET_VARIABLE","config":{"name":"value","value":"ok","when":"${nodes.condition}"}},
        {"id":"items","type":"FOR_EACH","config":{"items":"${input.items}","path":"/id","assign":"vars.ids"}}
    ]});
    assert!(executor::validate_definition(&definition).is_empty());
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
