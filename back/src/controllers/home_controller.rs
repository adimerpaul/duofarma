use axum::Json;
use axum::extract::State;
use axum::http::header;
use axum::response::{Html, IntoResponse};
use serde_json::{Value, json};
use sqlx::MySqlPool;

// GET / -> página de bienvenida del back (va dentro del binario)
pub async fn pagina() -> Html<&'static str> {
    Html(include_str!("../../static/index.html"))
}

// GET /logo.jpg -> logo de la farmacia
pub async fn logo() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/jpeg")],
        include_bytes!("../../static/logo.jpg").as_slice(),
    )
}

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
