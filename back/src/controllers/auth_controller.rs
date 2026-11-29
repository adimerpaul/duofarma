use crate::auth::{self, UsuarioAuth};
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::token::Token;
use crate::models::usuario::Usuario;
use crate::peticion::InfoPeticion;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct LoginRequest {
    usuario: String, // username o email
    password: String,
    dispositivo: Option<String>, // opcional: "web", "celular"...
}

#[derive(Deserialize)]
pub struct CambiarPasswordRequest {
    actual: String,
    nueva: String,
}

// POST /api/login
pub async fn login(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Json(datos): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let error = || AppError::new(StatusCode::UNAUTHORIZED, "Usuario o contraseña incorrectos");

    let usuario = Usuario::buscar_para_login(&db, datos.usuario.trim())
        .await?
        .filter(|u| u.deleted_at.is_none())
        .ok_or_else(error)?;

    if !bcrypt::verify(&datos.password, &usuario.password)? {
        return Err(error());
    }

    // Como Hash::needsRehash(): si se guardó con otro cost, se rehashea con 10
    if !usuario.password.starts_with("$2b$10$") && !usuario.password.starts_with("$2y$10$") {
        let nuevo_hash = bcrypt::hash(&datos.password, 10)?;
        Usuario::actualizar_password(&db, usuario.id, &nuevo_hash).await?;
    }

    // Crea el token y guarda SU HASH en personal_access_tokens
    let token = auth::generar_token();
    let dispositivo = datos.dispositivo.unwrap_or_else(|| "web".to_string());
    Token::crear(&db, usuario.id, &dispositivo, &auth::hash_token(&token)).await?;

    let info = InfoPeticion { usuario_id: Some(usuario.id), ..info };
    Audit::registrar(&db, &info, "login", "usuarios", usuario.id, None, None).await?;

    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "user": usuario
    })))
}

// POST /api/logout -> borra el token actual
pub async fn logout(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
) -> Result<impl IntoResponse, AppError> {
    Token::eliminar(&db, yo.token_id, yo.usuario_id).await?;
    Audit::registrar(&db, &info, "logout", "usuarios", yo.usuario_id, None, None).await?;
    Ok(Json(json!({ "message": "Sesión cerrada" })))
}

// GET /api/me -> el usuario dueño del token
pub async fn me(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, yo.usuario_id)
        .await?
        .ok_or_else(|| AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado"))?;
    Ok(Json(usuario))
}

// PUT /api/me/password -> cada usuario cambia su propia contraseña
pub async fn cambiar_password(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<CambiarPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, yo.usuario_id)
        .await?
        .ok_or_else(|| AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado"))?;

    if !bcrypt::verify(&datos.actual, &usuario.password)? {
        return Err(AppError::new(StatusCode::UNPROCESSABLE_ENTITY, "La contraseña actual no es correcta"));
    }
    if datos.nueva.len() < 6 {
        return Err(AppError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "La contraseña debe tener al menos 6 caracteres",
        ));
    }

    let hash = bcrypt::hash(&datos.nueva, 10)?;
    Usuario::actualizar_password(&db, usuario.id, &hash).await?;
    Audit::registrar(&db, &info, "password_changed", "usuarios", usuario.id, None, None).await?;
    Ok(Json(json!({ "message": "Contraseña actualizada" })))
}
