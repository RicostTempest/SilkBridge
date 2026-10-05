use std::{env, net::SocketAddr, path::PathBuf};

use swagger_local_workbench::connect_database;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let database_url = env::var("WORKBENCH_DATABASE_URL").unwrap_or_else(|_| {
        let path = default_database_path()
            .to_string_lossy()
            .replace('\\', "/");
        format!("sqlite://{path}")
    });
    let db = connect_database(&database_url).await?;
    let configured_port = swagger_local_workbench::configured_listen_port(&db).await;
    let address: SocketAddr = env::var("WORKBENCH_BIND")
        .unwrap_or_else(|_| format!("127.0.0.1:{configured_port}"))
        .parse()?;

    tracing::info!(%address, %database_url, "local API workbench is listening");
    let listener = tokio::net::TcpListener::bind(address).await?;
    axum::serve(listener, swagger_local_workbench::build_router(db)).await?;
    Ok(())
}

fn default_database_path() -> PathBuf {
    let mut root = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    root.push("SwaggerLocalWorkbench");
    std::fs::create_dir_all(&root).expect("create local application data directory");
    root.push("workbench.sqlite");
    root
}
