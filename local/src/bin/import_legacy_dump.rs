use std::{collections::HashSet, env, fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use sqlx::{sqlite::{SqliteConnectOptions, SqlitePoolOptions}, Row};

type RowData = Vec<Option<String>>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let dump_path = PathBuf::from(args.next().ok_or("usage: import_legacy_dump <mysql-dump.sql> <sqlite-db>")?);
    let db_path = PathBuf::from(args.next().ok_or("usage: import_legacy_dump <mysql-dump.sql> <sqlite-db>")?);
    let dump = fs::read_to_string(&dump_path)?;
    let (projects, sources) = parse_dump(&dump)?;
    let options = SqliteConnectOptions::new().filename(&db_path).create_if_missing(true).foreign_keys(true);
    let db = SqlitePoolOptions::new().max_connections(1).connect_with(options).await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    let counts = sqlx::query("SELECT (SELECT COUNT(*) FROM projects) AS projects, (SELECT COUNT(*) FROM swagger_sources) AS sources")
        .fetch_one(&db).await?;
    if counts.get::<i64, _>("projects") != 0 || counts.get::<i64, _>("sources") != 0 {
        return Err("target database is not empty; refusing to merge or overwrite data".into());
    }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let backup_path = db_path.with_file_name(format!("workbench-before-import-{stamp}.sqlite"));
    sqlx::query("VACUUM INTO ?").bind(backup_path.to_string_lossy().as_ref()).execute(&db).await?;

    let mut tx = db.begin().await?;
    let mut project_ids = HashSet::new();
    let mut project_count = 0;
    for row in projects {
        if int(&row, 7)? != 0 { continue; }
        let id = int(&row, 0)?;
        sqlx::query("INSERT INTO projects (id,name,description,base_path,header_filters,created_at,updated_at) VALUES (?,?,?,?,?,?,?)")
            .bind(id).bind(text(&row, 1)?).bind(&row[2]).bind(&row[3]).bind(&row[4])
            .bind(value_or(&row, 5, "CURRENT_TIMESTAMP")).bind(value_or(&row, 6, "CURRENT_TIMESTAMP"))
            .execute(&mut *tx).await?;
        project_ids.insert(id);
        project_count += 1;
    }
    let mut source_count = 0;
    for row in sources {
        if int(&row, 30)? != 0 { continue; }
        let project_id = int(&row, 1)?;
        if !project_ids.contains(&project_id) { continue; }
        sqlx::query("INSERT INTO swagger_sources (id,project_id,name,url,auth_header,credential_ref,enabled,weight,route_prefix,source_type,cache_policy,authenticator_type,sso_session_url,sso_token_url,sso_app_id,sso_session_account_field,sso_session_app_id_field,sso_session_code_json_path,sso_token_session_code_field,sso_token_app_id_field,sso_token_json_path,fail_count,last_heartbeat_at,last_heartbeat_status,last_fetched_at,cached_swagger_json,cached_at,last_fetch_status,last_fetch_error,created_at,updated_at) VALUES (?,?,?,?,NULLIF(?,''),NULL,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(int(&row, 0)?).bind(project_id).bind(text(&row, 2)?).bind(text(&row, 3)?)
            .bind(&row[4]).bind(int(&row, 5)?).bind(int(&row, 6)?).bind(&row[7]).bind(text_or(&row, 8, "STABLE"))
            .bind(text_or(&row, 9, "FALLBACK")).bind(text_or(&row, 10, "NONE"))
            .bind(&row[11]).bind(&row[12]).bind(&row[13]).bind(&row[14]).bind(&row[15]).bind(&row[16])
            .bind(&row[17]).bind(&row[18]).bind(&row[19]).bind(int(&row, 24)?)
            .bind(&row[25]).bind(&row[26]).bind(&row[27]).bind(&row[20]).bind(&row[21])
            .bind(&row[22]).bind(&row[23]).bind(value_or(&row, 28, "CURRENT_TIMESTAMP"))
            .bind(value_or(&row, 29, "CURRENT_TIMESTAMP"))
            .execute(&mut *tx).await?;
        source_count += 1;
    }
    tx.commit().await?;
    println!("Imported {project_count} projects and {source_count} Swagger sources.");
    println!("SQLite safety backup: {}", backup_path.display());
    Ok(())
}

fn parse_dump(dump: &str) -> Result<(Vec<RowData>, Vec<RowData>), Box<dyn std::error::Error>> {
    let statements = split_statements(dump);
    let mut projects = Vec::new();
    let mut sources = Vec::new();
    for statement in statements {
        let table = if statement.starts_with("INSERT INTO `st_project`") { "st_project" }
            else if statement.starts_with("INSERT INTO `st_swagger_source`") { "st_swagger_source" }
            else { continue };
        let rows = parse_insert(&statement)?;
        if table == "st_project" { projects.extend(rows); } else { sources.extend(rows); }
    }
    Ok((projects, sources))
}

fn split_statements(sql: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let (mut start, mut quoted, mut escaped) = (0, false, false);
    for (index, ch) in sql.char_indices() {
        if quoted {
            if escaped { escaped = false; continue; }
            if ch == '\\' { escaped = true; continue; }
            if ch == '\'' { quoted = false; }
        } else if ch == '\'' { quoted = true; }
        else if ch == ';' {
            statements.push(sql[start..=index].trim().to_owned());
            start = index + ch.len_utf8();
        }
    }
    if start < sql.len() { statements.push(sql[start..].trim().to_owned()); }
    statements
}

fn parse_insert(statement: &str) -> Result<Vec<RowData>, Box<dyn std::error::Error>> {
    let values_at = statement.find(" VALUES").ok_or("INSERT has no VALUES section")? + 7;
    let data = &statement[values_at..];
    let chars = data.chars().collect::<Vec<_>>();
    let mut cursor = 0;
    let mut rows = Vec::new();
    while cursor < chars.len() {
        while cursor < chars.len() && (chars[cursor].is_whitespace() || chars[cursor] == ',') { cursor += 1; }
        if cursor >= chars.len() || chars[cursor] == ';' { break; }
        if chars[cursor] != '(' { return Err("expected a value tuple".into()); }
        cursor += 1;
        let mut row = Vec::new();
        loop {
            while cursor < chars.len() && chars[cursor].is_whitespace() { cursor += 1; }
            if cursor >= chars.len() { return Err("unterminated value tuple".into()); }
            if chars[cursor] == '\'' {
                cursor += 1;
                let mut value = String::new();
                while cursor < chars.len() {
                    let ch = chars[cursor]; cursor += 1;
                    if ch == '\\' {
                        if cursor >= chars.len() { return Err("unterminated MySQL escape".into()); }
                        let escaped = chars[cursor]; cursor += 1;
                        value.push(match escaped { '0' => '\0', 'b' => '\u{0008}', 'n' => '\n', 'r' => '\r', 't' => '\t', 'Z' => '\u{001a}', other => other });
                    } else if ch == '\'' {
                        if cursor < chars.len() && chars[cursor] == '\'' { value.push('\''); cursor += 1; } else { break; }
                    } else { value.push(ch); }
                }
                row.push(Some(value));
            } else {
                let start = cursor;
                while cursor < chars.len() && chars[cursor] != ',' && chars[cursor] != ')' { cursor += 1; }
                let value = chars[start..cursor].iter().collect::<String>().trim().to_owned();
                row.push(if value.eq_ignore_ascii_case("NULL") { None } else { Some(value) });
            }
            while cursor < chars.len() && chars[cursor].is_whitespace() { cursor += 1; }
            match chars.get(cursor) {
                Some(',') => cursor += 1,
                Some(')') => { cursor += 1; break; },
                _ => return Err("expected comma or closing parenthesis".into()),
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

fn text(row: &[Option<String>], index: usize) -> Result<&str, Box<dyn std::error::Error>> {
    row.get(index).and_then(Option::as_deref).ok_or_else(|| format!("required text field {index} is null or missing").into())
}
fn text_or<'a>(row: &'a [Option<String>], index: usize, fallback: &'a str) -> &'a str { row.get(index).and_then(Option::as_deref).unwrap_or(fallback) }
fn value_or<'a>(row: &'a [Option<String>], index: usize, fallback: &'a str) -> &'a str { text_or(row,index,fallback) }
fn int(row: &[Option<String>], index: usize) -> Result<i64, Box<dyn std::error::Error>> {
    Ok(text(row, index)?.parse()?)
}
