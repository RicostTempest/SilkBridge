pub mod error;
pub mod credentials;
pub mod authenticators;
pub mod executor;
pub mod models;
pub mod routes;
pub mod state;
pub mod swagger;

pub use routes::handle_mcp_request;

use reqwest::Client;
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool};
use std::path::PathBuf;
use std::str::FromStr;

use crate::{routes::router, state::AppState};

pub async fn connect_database(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?.create_if_missing(true).foreign_keys(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    crate::authenticators::seed_example(&pool).await.map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    Ok(pool)
}

pub fn build_state(db: SqlitePool) -> AppState {
    AppState {
        db,
        http: Client::builder()
            .user_agent("swagger-local-workbench/0.1")
            .build()
            .expect("HTTP client configuration is valid"),
    }
}

pub fn build_router(db: SqlitePool) -> axum::Router {
    router(build_state(db))
}

pub async fn configured_listen_port(db: &SqlitePool) -> u16 {
    sqlx::query_scalar::<_, String>("SELECT value FROM workbench_settings WHERE key = 'listen_port'")
        .fetch_optional(db).await.ok().flatten().and_then(|value| value.parse::<u16>().ok()).filter(|port| (1024..=65535).contains(port)).unwrap_or(7363)
}

/// Resolve the shared local database location used by the desktop app and
/// standalone MCP server.
pub fn default_database_path() -> PathBuf {
    let mut root = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
    } else if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(path)
    } else {
        std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
            .join(".local").join("share")
    };
    root.push("com.example.swaggerlocalworkbench");
    std::fs::create_dir_all(&root).expect("create local application data directory");
    root.push("workbench.sqlite");
    root
}
