use crate::errors::AppError;
use crate::models::audit::Audit;
use axum::extract::State;
use axum::response::IntoResponse;
use axum::Json;
use sqlx::MySqlPool;

// GET /api/audits -> últimos 100 movimientos
pub async fn index(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    Ok(Json(Audit::recientes(&db).await?))
}
