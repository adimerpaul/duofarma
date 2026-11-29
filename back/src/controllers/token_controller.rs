use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::token::Token;
use crate::peticion::InfoPeticion;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde_json::json;
use sqlx::MySqlPool;

// GET /api/tokens -> mis sesiones abiertas
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    let tokens = Token::de_usuario(&db, yo.usuario_id).await?;
    Ok(Json(
        json!({ "token_actual": yo.token_id, "tokens": tokens }),
    ))
}

// DELETE /api/tokens/{id} -> cierra la sesión de ese dispositivo
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    if !Token::eliminar(&db, id, yo.usuario_id).await? {
        return Err(AppError::new(StatusCode::NOT_FOUND, "Token no encontrado"));
    }
    Audit::registrar(
        &db,
        &info,
        "token_revoked",
        "personal_access_tokens",
        id,
        None,
        None,
    )
    .await?;
    Ok(Json(json!({ "message": "Token eliminado" })))
}

// DELETE /api/tokens -> cierra sesión en TODOS los dispositivos
pub async fn destroy_all(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
) -> Result<impl IntoResponse, AppError> {
    let cantidad = Token::eliminar_de_usuario(&db, yo.usuario_id).await?;
    Audit::registrar(
        &db,
        &info,
        "logout_all",
        "usuarios",
        yo.usuario_id,
        None,
        None,
    )
    .await?;
    Ok(Json(
        json!({ "message": "Sesiones cerradas", "cantidad": cantidad }),
    ))
}
