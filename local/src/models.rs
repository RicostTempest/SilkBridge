use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub base_path: Option<String>,
    pub header_filters: Option<String>,
    pub proxy_prefix: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SwaggerSource {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub url: String,
    pub auth_header: Option<String>,
    pub credential_ref: Option<String>,
    pub enabled: bool,
    pub weight: i64,
    pub route_prefix: Option<String>,
    pub source_type: String,
    pub cache_policy: String,
    pub authenticator_type: String,
    pub authenticator_profile_id: Option<i64>,
    pub sso_session_url: Option<String>,
    pub sso_token_url: Option<String>,
    pub sso_app_id: Option<String>,
    pub sso_session_account_field: Option<String>,
    pub sso_session_app_id_field: Option<String>,
    pub sso_session_code_json_path: Option<String>,
    pub sso_token_session_code_field: Option<String>,
    pub sso_token_app_id_field: Option<String>,
    pub sso_token_json_path: Option<String>,
    pub fail_count: i64,
    pub last_heartbeat_at: Option<String>,
    pub last_heartbeat_status: Option<String>,
    pub last_fetched_at: Option<String>,
    #[serde(skip_serializing)]
    pub cached_swagger_json: Option<String>,
    pub cached_at: Option<String>,
    pub last_fetch_status: Option<String>,
    pub last_fetch_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProject {
    pub name: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub base_path: Option<String>,
    pub header_filters: Option<String>,
    pub proxy_prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub base_path: Option<String>,
    pub header_filters: Option<String>,
    pub proxy_prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSource {
    pub name: String,
    pub url: String,
    pub auth_header: Option<String>,
    pub credential_ref: Option<String>,
    pub enabled: Option<bool>,
    pub weight: Option<i64>,
    pub route_prefix: Option<String>,
    pub source_type: Option<String>,
    pub cache_policy: Option<String>,
    pub authenticator_type: Option<String>,
    pub authenticator_profile_id: Option<i64>,
    pub sso_session_url: Option<String>,
    pub sso_token_url: Option<String>,
    pub sso_app_id: Option<String>,
    pub sso_session_account_field: Option<String>,
    pub sso_session_app_id_field: Option<String>,
    pub sso_session_code_json_path: Option<String>,
    pub sso_token_session_code_field: Option<String>,
    pub sso_token_app_id_field: Option<String>,
    pub sso_token_json_path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSource {
    pub name: String,
    pub url: String,
    pub auth_header: Option<String>,
    pub credential_ref: Option<String>,
    pub enabled: Option<bool>,
    pub weight: Option<i64>,
    pub route_prefix: Option<String>,
    pub source_type: Option<String>,
    pub cache_policy: Option<String>,
    pub authenticator_type: Option<String>,
    pub authenticator_profile_id: Option<i64>,
    pub sso_session_url: Option<String>,
    pub sso_token_url: Option<String>,
    pub sso_app_id: Option<String>,
    pub sso_session_account_field: Option<String>,
    pub sso_session_app_id_field: Option<String>,
    pub sso_session_code_json_path: Option<String>,
    pub sso_token_session_code_field: Option<String>,
    pub sso_token_app_id_field: Option<String>,
    pub sso_token_json_path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugRequest {
    pub source_id: i64,
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub query: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub headers: std::collections::HashMap<String, String>,
    pub body: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CredentialRequest {
    pub reference: String,
    pub secret: String,
}

#[derive(Debug, Deserialize)]
pub struct CredentialDeleteRequest {
    pub reference: String,
}

#[derive(Debug, Deserialize)]
pub struct InspectSource {
    pub url: String,
    pub auth_header: Option<String>,
    pub name: Option<String>,
    pub weight: Option<i64>,
    pub source_type: Option<String>,
    pub cache_policy: Option<String>,
    pub authenticator_type: Option<String>,
    pub authenticator_profile_id: Option<i64>,
    pub sso_session_url: Option<String>,
    pub sso_token_url: Option<String>,
    pub sso_app_id: Option<String>,
    pub sso_session_account_field: Option<String>,
    pub sso_session_app_id_field: Option<String>,
    pub sso_session_code_json_path: Option<String>,
    pub sso_token_session_code_field: Option<String>,
    pub sso_token_app_id_field: Option<String>,
    pub sso_token_json_path: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenResolveRequest {
    #[serde(default)]
    pub account: String,
    pub input: Option<serde_json::Value>,
    pub token_header: Option<String>,
    pub source_id: Option<i64>,
    pub profile_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SwaggerInspection {
    pub url: String,
    pub format: String,
    pub title: Option<String>,
    pub version: Option<String>,
    pub path_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiOperation {
    pub source_id: i64,
    pub source_name: String,
    pub method: String,
    pub path: String,
    pub operation_id: Option<String>,
    pub summary: Option<String>,
    pub parameters: serde_json::Value,
    pub request_body: serde_json::Value,
    pub responses: serde_json::Value,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ApiFlow {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub definition_json: String,
    pub input_schema_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateFlow {
    pub name: String,
    pub description: Option<String>,
    pub definition: serde_json::Value,
    pub input_schema: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct RunFlow {
    #[serde(default)]
    pub input: serde_json::Value,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FlowRun {
    pub id: i64,
    pub flow_id: i64,
    pub status: String,
    pub input_json: String,
    pub flow_snapshot_json: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub duration_ms: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FlowNodeRun {
    pub id: i64,
    pub run_id: i64,
    pub node_id: String,
    pub node_type: String,
    pub status: String,
    pub input_json: Option<String>,
    pub output_json: Option<String>,
    pub variables_json: Option<String>,
    pub assertion_json: Option<String>,
    pub duration_ms: Option<i64>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupDocument {
    pub format: String,
    pub version: i32,
    pub exported_at: String,
    pub projects: Vec<BackupProject>,
    pub sources: Vec<BackupSource>,
    pub flows: Vec<BackupFlow>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupProject {
    pub source_id: i64,
    pub name: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub base_path: Option<String>,
    pub proxy_prefix: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeConfig {
    pub listen_port: u16,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRuntimeConfig {
    pub listen_port: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupSource {
    pub source_id: i64,
    pub project_source_id: i64,
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupFlow {
    pub source_id: i64,
    pub project_source_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub definition: serde_json::Value,
    pub input_schema: Option<serde_json::Value>,
}
