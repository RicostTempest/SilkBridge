use std::io::{self, BufRead, Write};

use serde_json::{json, Value};
use swagger_local_workbench::{connect_database, default_database_path, handle_mcp_request};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("WORKBENCH_DATABASE_URL").unwrap_or_else(|_| {
        format!("sqlite://{}", default_database_path().to_string_lossy().replace('\\', "/"))
    });
    let db = connect_database(&database_url).await?;
    let state = swagger_local_workbench::build_state(db);
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() { continue; }
        let request: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(error) => {
                write_response(&mut stdout, json!({
                    "jsonrpc": "2.0", "id": Value::Null,
                    "error": {"code": -32700, "message": error.to_string()}
                }))?;
                continue;
            }
        };
        // MCP notifications do not receive a response.
        if request.get("id").is_none() { continue; }
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let response = match handle_mcp_request(&state, request).await {
            Ok(value) => value,
            Err(error) => json!({"jsonrpc":"2.0", "id":id, "error":{"code":-32000,"message":error.to_string()}}),
        };
        write_response(&mut stdout, response)?;
    }
    Ok(())
}

fn write_response(stdout: &mut impl Write, response: Value) -> io::Result<()> {
    serde_json::to_writer(&mut *stdout, &response)?;
    stdout.write_all(b"\n")?;
    stdout.flush()
}
