use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};
use sqlx::MySqlPool;

// GET /api -> información de la API (para saber si está viva)
pub async fn index(State(db): State<MySqlPool>) -> Json<Value> {
    let base_de_datos = match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => "conectada",
        Err(_) => "sin conexión",
    };

    Json(json!({
        "nombre": "DuoFarma API",
        "version": env!("CARGO_PKG_VERSION"),
        "estado": "funcionando",
        "base_de_datos": base_de_datos,
        "hora_servidor": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    }))
}
