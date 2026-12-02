use crate::archivos;
use crate::auth::{self, UsuarioAuth};
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::permiso::Permiso;
use crate::models::sucursal::{Sucursal, SucursalCorta};
use crate::models::token::Token;
use crate::models::usuario::{PASSWORD_POR_DEFECTO, Usuario};
use crate::peticion::InfoPeticion;
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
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

#[derive(Deserialize)]
pub struct PerfilRequest {
    nombre: String,
    email: Option<String>,
    celular: Option<String>,
}

// El usuario con la lista de sus permisos (lo que necesita el front)
#[derive(Serialize)]
pub struct UsuarioConPermisos {
    #[serde(flatten)]
    usuario: Usuario,
    sucursal: Option<String>, // nombre de su sucursal (se muestra en el encabezado)
    // Sucursales en las que puede trabajar (el menú tiene una sección por cada una):
    // todas las activas con "Todas las Sucursales", si no solo la suya
    sucursales: Vec<SucursalCorta>,
    permisos: Vec<String>,
}

pub async fn con_permisos(
    db: &MySqlPool,
    usuario: Usuario,
) -> Result<UsuarioConPermisos, AppError> {
    let permisos = Permiso::nombres_de(db, usuario.id).await?;
    let sucursal = Sucursal::nombre_de(db, usuario.sucursal_id).await?;
    let todas = permisos.iter().any(|p| p == "Todas las Sucursales");
    let sucursales = Sucursal::para_menu(db, usuario.sucursal_id, todas).await?;
    Ok(UsuarioConPermisos {
        usuario,
        sucursal,
        sucursales,
        permisos,
    })
}

async fn usuario_actual(db: &MySqlPool, yo: &UsuarioAuth) -> Result<Usuario, AppError> {
    Usuario::buscar(db, yo.usuario_id)
        .await?
        .ok_or_else(|| AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado"))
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

    if usuario.bloqueado {
        return Err(AppError::new(
            StatusCode::FORBIDDEN,
            "Usuario bloqueado. Contacte al administrador",
        ));
    }

    // Como Hash::needsRehash(): si se guardó con otro cost, se rehashea con 10
    if !usuario.password.starts_with("$2b$10$") && !usuario.password.starts_with("$2y$10$") {
        let nuevo_hash = bcrypt::hash(&datos.password, 10)?;
        Usuario::actualizar_password(&db, usuario.id, &nuevo_hash, usuario.debe_cambiar_password)
            .await?;
    }

    // Crea el token y guarda SU HASH en personal_access_tokens
    let token = auth::generar_token();
    let dispositivo = datos.dispositivo.unwrap_or_else(|| "web".to_string());
    Token::crear(&db, usuario.id, &dispositivo, &auth::hash_token(&token)).await?;

    let info = InfoPeticion {
        usuario_id: Some(usuario.id),
        ..info
    };
    Audit::registrar(&db, &info, "login", "usuarios", usuario.id, None, None).await?;

    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "user": con_permisos(&db, usuario).await?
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

// GET /api/me -> el usuario dueño del token, con sus permisos
pub async fn me(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = usuario_actual(&db, &yo).await?;
    Ok(Json(con_permisos(&db, usuario).await?))
}

// PUT /api/me -> el usuario edita sus propios datos de contacto
pub async fn actualizar_perfil(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<PerfilRequest>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = usuario_actual(&db, &yo).await?;
    let invalido = |m: &str| AppError::new(StatusCode::UNPROCESSABLE_ENTITY, m);

    let nombre = datos.nombre.trim();
    let email = datos
        .email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty());
    let celular = datos
        .celular
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty());
    if nombre.is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    if email.is_some_and(|e| !e.contains('@')) {
        return Err(invalido("Email inválido"));
    }

    let nuevos = crate::models::usuario::DatosUsuario {
        nombre,
        username: &usuario.username,
        email,
        celular,
        ci: usuario.ci.as_deref(),
    };
    if let Some(mensaje) = Usuario::duplicado(&db, &nuevos, usuario.id).await? {
        return Err(invalido(mensaje));
    }
    Usuario::actualizar(&db, usuario.id, &nuevos).await?;

    let antes =
        json!({ "nombre": usuario.nombre, "email": usuario.email, "celular": usuario.celular });
    let despues = json!({ "nombre": nombre, "email": email, "celular": celular });
    Audit::registrar(
        &db,
        &info,
        "updated",
        "usuarios",
        usuario.id,
        Some(antes),
        Some(despues),
    )
    .await?;

    let usuario = usuario_actual(&db, &yo).await?;
    Ok(Json(con_permisos(&db, usuario).await?))
}

// PUT /api/me/password -> cada usuario cambia su propia contraseña
pub async fn cambiar_password(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<CambiarPasswordRequest>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = usuario_actual(&db, &yo).await?;
    let invalido = |m: &str| AppError::new(StatusCode::UNPROCESSABLE_ENTITY, m);

    if !bcrypt::verify(&datos.actual, &usuario.password)? {
        return Err(invalido("La contraseña actual no es correcta"));
    }
    if datos.nueva.len() < 6 {
        return Err(invalido("La contraseña debe tener al menos 6 caracteres"));
    }
    if datos.nueva == PASSWORD_POR_DEFECTO || datos.nueva == datos.actual {
        return Err(invalido("Elige una contraseña diferente"));
    }

    let hash = bcrypt::hash(&datos.nueva, 10)?;
    Usuario::actualizar_password(&db, usuario.id, &hash, false).await?;

    // Cierra las demás sesiones de este usuario (la actual sigue abierta)
    for token in Token::de_usuario(&db, usuario.id).await? {
        if token.id != yo.token_id {
            Token::eliminar(&db, token.id, usuario.id).await?;
        }
    }

    Audit::registrar(
        &db,
        &info,
        "password_changed",
        "usuarios",
        usuario.id,
        None,
        None,
    )
    .await?;
    Ok(Json(json!({ "message": "Contraseña actualizada" })))
}

// POST /api/me/avatar -> el usuario cambia su propia foto
pub async fn subir_avatar(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let usuario = usuario_actual(&db, &yo).await?;
    let bytes = archivos::leer_imagen(multipart).await?;
    let nombre = archivos::guardar_avatar(bytes, usuario.id).await?;

    Usuario::actualizar_avatar(&db, usuario.id, Some(&nombre)).await?;
    archivos::borrar_avatar(usuario.avatar.as_deref());

    Audit::registrar(
        &db,
        &info,
        "avatar_updated",
        "usuarios",
        usuario.id,
        Some(json!({ "avatar": usuario.avatar })),
        Some(json!({ "avatar": nombre })),
    )
    .await?;
    Ok(Json(json!({ "avatar": nombre })))
}
