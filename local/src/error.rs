use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;
use std::error::Error as StdError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("request error: {0}")]
    Request(#[from] reqwest::Error),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("flow execution error: {0}")]
    Execution(String),
    #[error("credential store error: {0}")]
    Credential(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self {
            Self::InvalidInput(_) => StatusCode::BAD_REQUEST,
            Self::Execution(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Credential(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Database(_) | Self::Request(_) => StatusCode::BAD_GATEWAY,
        };
        let message = match &self {
            Self::Request(error) => request_error_detail(error),
            _ => self.to_string(),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

fn request_error_detail(error: &reqwest::Error) -> String {
    let mut detail = error.to_string();
    let mut current: &dyn StdError = error;
    while let Some(source) = current.source() {
        let source_text = source.to_string();
        if !source_text.is_empty() && !detail.contains(&source_text) {
            detail.push_str(": ");
            detail.push_str(&source_text);
        }
        current = source;
    }
    let hint = if error.is_timeout() {
        "连接超时，请检查服务是否可达和端口是否开放"
    } else if error.is_connect() {
        "连接失败，请检查地址、端口、防火墙以及 HTTPS/TLS 配置"
    } else if error.is_builder() {
        "请求构造失败，请检查 URL、Header 或请求体参数"
    } else if error.is_decode() {
        "响应解析失败，请检查服务端返回内容"
    } else {
        "请求尚未获得有效的 HTTP 响应"
    };
    format!("request error: {detail}（{hint}）")
}
