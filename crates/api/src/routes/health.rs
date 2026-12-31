use axum::Json;
use serde_json::{Value, json};

/// `GET /health`: the API process is up. It needs no database or secrets.
pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
