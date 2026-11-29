use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::token::Token;
use crate::models::usuario::{Usuario, ROLES};
use crate::peticion::InfoPeticion;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

// Email vacío -> NULL
fn limpiar_email(email: Option<String>) -> Option<String> {
    email.map(|e| e.trim().to_string()).filter(|e| !e.is_empty())
}

fn validar(nombre: &str, username: &str, email: Option<&str>, rol: &str) -> Result<(), AppError> {
    if nombre.trim().is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    if username.trim().len() < 3 || username.contains(' ') {
        return Err(invalido("El usuario debe tener al menos 3 caracteres y sin espacios"));
    }
    if email.is_some_and(|e| !e.contains('@')) {
        return Err(invalido("Email inválido"));
    }
    if !ROLES.contains(&rol) {
        return Err(invalido("Rol inválido"));
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct CrearRequest {
    nombre: String,
    username: String,
    email: Option<String>,
    password: String,
    rol: String,
}

// Al editar todo es opcional: solo cambia lo que mandes
#[derive(Deserialize)]
pub struct ActualizarRequest {
    nombre: Option<String>,
    username: Option<String>,
    email: Option<String>,
    password: Option<String>,
    rol: Option<String>,
}

// GET /api/usuarios
pub async fn index(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    Ok(Json(Usuario::todos(&db).await?))
}

// GET /api/usuarios/eliminados
pub async fn eliminados(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    Ok(Json(Usuario::eliminados(&db).await?))
}

// GET /api/usuarios/{id}
pub async fn show(State(db): State<MySqlPool>, Path(id): Path<u64>) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Ok(Json(usuario))
}

// POST /api/usuarios
pub async fn store(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Json(datos): Json<CrearRequest>,
) -> Result<impl IntoResponse, AppError> {
    let nombre = datos.nombre.trim();
    let username = datos.username.trim();
    let email = limpiar_email(datos.email);
    validar(nombre, username, email.as_deref(), &datos.rol)?;
    if datos.password.len() < 6 {
        return Err(invalido("La contraseña debe tener al menos 6 caracteres"));
    }
    if let Some(mensaje) = Usuario::existe(&db, username, email.as_deref(), 0).await? {
        return Err(invalido(mensaje));
    }

    let hash = bcrypt::hash(&datos.password, 10)?;
    let id = Usuario::crear(&db, nombre, username, email.as_deref(), &hash, &datos.rol).await?;

    let nuevos = json!({ "nombre": nombre, "username": username, "email": email, "rol": datos.rol });
    Audit::registrar(&db, &info, "created", "usuarios", id, None, Some(nuevos)).await?;

    Ok((StatusCode::CREATED, Json(json!({ "message": "Usuario creado", "id": id }))))
}

// PUT /api/usuarios/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<ActualizarRequest>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    let nombre = datos.nombre.unwrap_or_else(|| usuario.nombre.clone()).trim().to_string();
    let username = datos.username.unwrap_or_else(|| usuario.username.clone()).trim().to_string();
    let email = match datos.email {
        Some(e) => limpiar_email(Some(e)),
        None => usuario.email.clone(),
    };
    let rol = datos.rol.unwrap_or_else(|| usuario.rol.clone());
    validar(&nombre, &username, email.as_deref(), &rol)?;

    // Un admin no puede quitarse a sí mismo el rol de administrador
    if id == yo.usuario_id && rol != "ADMIN" {
        return Err(invalido("No puedes quitarte el rol de administrador"));
    }
    if let Some(mensaje) = Usuario::existe(&db, &username, email.as_deref(), id).await? {
        return Err(invalido(mensaje));
    }

    // Solo se vuelve a hashear si mandaron una contraseña nueva
    let password = match datos.password.filter(|p| !p.is_empty()) {
        Some(p) if p.len() < 6 => return Err(invalido("La contraseña debe tener al menos 6 caracteres")),
        Some(p) => bcrypt::hash(&p, 10)?,
        None => usuario.password.clone(),
    };

    Usuario::actualizar(&db, id, &nombre, &username, email.as_deref(), &password, &rol).await?;

    let anteriores = json!({ "nombre": usuario.nombre, "username": usuario.username, "email": usuario.email, "rol": usuario.rol });
    let nuevos = json!({ "nombre": nombre, "username": username, "email": email, "rol": rol });
    Audit::registrar(&db, &info, "updated", "usuarios", id, Some(anteriores), Some(nuevos)).await?;

    Ok(Json(json!({ "message": "Usuario actualizado" })))
}

// DELETE /api/usuarios/{id} -> soft delete + cierra todas sus sesiones
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    if id == yo.usuario_id {
        return Err(invalido("No puedes eliminar tu propio usuario"));
    }
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    Usuario::eliminar(&db, id).await?;
    Token::eliminar_de_usuario(&db, id).await?;

    Audit::registrar(&db, &info, "deleted", "usuarios", id, Some(json!(usuario)), None).await?;
    Ok(Json(json!({ "message": "Usuario eliminado" })))
}

// PUT /api/usuarios/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    if !Usuario::restaurar(&db, id).await? {
        return Err(AppError::new(StatusCode::NOT_FOUND, "No hay un usuario eliminado con ese id"));
    }
    Audit::registrar(&db, &info, "restored", "usuarios", id, None, None).await?;
    Ok(Json(json!({ "message": "Usuario restaurado" })))
}
