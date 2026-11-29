use crate::archivos;
use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::permiso::Permiso;
use crate::models::sucursal::Sucursal;
use crate::models::token::Token;
use crate::models::usuario::{DatosUsuario, PASSWORD_POR_DEFECTO, Usuario};
use crate::peticion::InfoPeticion;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

// Texto vacío -> None
fn opcional(valor: &Option<String>) -> Option<&str> {
    valor.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

fn validar(datos: &DatosUsuario) -> Result<(), AppError> {
    if datos.nombre.is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    if datos.username.len() < 3 || datos.username.contains(char::is_whitespace) {
        return Err(invalido(
            "El usuario debe tener al menos 3 caracteres y sin espacios",
        ));
    }
    if datos.email.is_some_and(|e| !e.contains('@')) {
        return Err(invalido("Email inválido"));
    }
    Ok(())
}

fn json_datos(d: &DatosUsuario) -> serde_json::Value {
    json!({
        "nombre": d.nombre, "username": d.username, "email": d.email,
        "celular": d.celular, "ci": d.ci
    })
}

// Datos que llegan del formulario
#[derive(Deserialize)]
pub struct UsuarioRequest {
    nombre: String,
    username: String,
    email: Option<String>,
    celular: Option<String>,
    ci: Option<String>,
    password: Option<String>,   // solo al crear
    permisos: Option<Vec<u64>>, // ids; requiere "Gestionar Permisos"
    sucursal_id: Option<u64>,   // obligatoria al crear
}

// La sucursal debe existir y estar activa
async fn validar_sucursal(db: &MySqlPool, sucursal_id: Option<u64>) -> Result<u64, AppError> {
    let id = sucursal_id.ok_or_else(|| invalido("Elige la sucursal del usuario"))?;
    if !Sucursal::disponible(db, id).await? {
        return Err(invalido("La sucursal no existe o está inactiva"));
    }
    Ok(id)
}

impl UsuarioRequest {
    fn datos(&self) -> DatosUsuario<'_> {
        DatosUsuario {
            nombre: self.nombre.trim(),
            username: self.username.trim(),
            email: opcional(&self.email),
            celular: opcional(&self.celular),
            ci: opcional(&self.ci),
        }
    }
}

#[derive(Deserialize)]
pub struct PermisosRequest {
    permisos: Vec<u64>,
}

// Fila de la tabla de usuarios
#[derive(Serialize)]
pub struct UsuarioFila {
    #[serde(flatten)]
    usuario: Usuario,
    permisos_count: i64,
    todos_los_permisos: bool,
}

// Guarda los permisos de un usuario. Nadie cambia los suyos propios
// (así no se quita por error "Gestionar Permisos" ni se da más de los que tiene).
async fn guardar_permisos(
    db: &MySqlPool,
    yo: &UsuarioAuth,
    info: &InfoPeticion,
    usuario_id: u64,
    permisos: &[u64],
) -> Result<(), AppError> {
    yo.exigir(db, "Gestionar Permisos").await?;
    if usuario_id == yo.usuario_id {
        return Err(invalido("No puedes cambiar tus propios permisos"));
    }
    let mut antes = Permiso::ids_de(db, usuario_id).await?;
    Permiso::sincronizar(db, usuario_id, permisos).await?;
    let mut despues = Permiso::ids_de(db, usuario_id).await?;
    antes.sort_unstable();
    despues.sort_unstable();
    if antes != despues {
        Audit::registrar(
            db,
            info,
            "permissions_updated",
            "usuarios",
            usuario_id,
            Some(json!({ "permisos": antes })),
            Some(json!({ "permisos": despues })),
        )
        .await?;
    }
    Ok(())
}

// GET /api/usuarios
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Usuarios").await?;
    let conteo = Permiso::conteo_por_usuario(&db).await?;
    let total = Permiso::total(&db).await?;
    let filas: Vec<UsuarioFila> = Usuario::todos(&db)
        .await?
        .into_iter()
        .map(|u| {
            let permisos_count = conteo.get(&u.id).copied().unwrap_or(0);
            UsuarioFila {
                usuario: u,
                permisos_count,
                todos_los_permisos: total > 0 && permisos_count >= total,
            }
        })
        .collect();
    Ok(Json(filas))
}

// GET /api/usuarios/eliminados
pub async fn eliminados(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Usuarios").await?;
    Ok(Json(Usuario::eliminados(&db).await?))
}

// GET /api/usuarios/{id}
pub async fn show(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Usuarios").await?;
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Ok(Json(usuario))
}

// POST /api/usuarios
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(req): Json<UsuarioRequest>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Usuarios").await?;
    let datos = req.datos();
    validar(&datos)?;

    // Sin contraseña -> 123456. Siempre debe cambiarla al entrar.
    let password = opcional(&req.password).unwrap_or(PASSWORD_POR_DEFECTO);
    if password.len() < 6 {
        return Err(invalido("La contraseña debe tener al menos 6 caracteres"));
    }
    if let Some(mensaje) = Usuario::duplicado(&db, &datos, 0).await? {
        return Err(invalido(mensaje));
    }
    let sucursal_id = validar_sucursal(&db, req.sucursal_id).await?;

    let hash = bcrypt::hash(password, 10)?;
    let id = Usuario::crear(&db, &datos, &hash, true).await?;
    Usuario::asignar_sucursal(&db, id, sucursal_id).await?;
    let mut nuevos = json_datos(&datos);
    nuevos["sucursal_id"] = json!(sucursal_id);
    Audit::registrar(&db, &info, "created", "usuarios", id, None, Some(nuevos)).await?;

    if let Some(permisos) = &req.permisos {
        guardar_permisos(&db, &yo, &info, id, permisos).await?;
    }

    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Usuario creado", "id": id })),
    ))
}

// PUT /api/usuarios/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(req): Json<UsuarioRequest>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Usuarios").await?;
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    let datos = req.datos();
    validar(&datos)?;
    if let Some(mensaje) = Usuario::duplicado(&db, &datos, id).await? {
        return Err(invalido(mensaje));
    }

    // Si no viene, se queda la que tenía
    let sucursal_id = match req.sucursal_id {
        Some(_) => Some(validar_sucursal(&db, req.sucursal_id).await?),
        None => usuario.sucursal_id,
    };

    Usuario::actualizar(&db, id, &datos).await?;
    if let Some(s) = sucursal_id
        && Some(s) != usuario.sucursal_id
    {
        Usuario::asignar_sucursal(&db, id, s).await?;
    }

    let anteriores = json!({
        "nombre": usuario.nombre, "username": usuario.username, "email": usuario.email,
        "celular": usuario.celular, "ci": usuario.ci, "sucursal_id": usuario.sucursal_id
    });
    let mut nuevos = json_datos(&datos);
    nuevos["sucursal_id"] = json!(sucursal_id);
    if anteriores != nuevos {
        Audit::registrar(
            &db,
            &info,
            "updated",
            "usuarios",
            id,
            Some(anteriores),
            Some(nuevos),
        )
        .await?;
    }

    if let Some(permisos) = &req.permisos {
        guardar_permisos(&db, &yo, &info, id, permisos).await?;
    }

    Ok(Json(json!({ "message": "Usuario actualizado" })))
}

// DELETE /api/usuarios/{id} -> soft delete + cierra todas sus sesiones
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Usuarios").await?;
    if id == yo.usuario_id {
        return Err(invalido("No puedes eliminar tu propio usuario"));
    }
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    Usuario::eliminar(&db, id).await?;
    Token::eliminar_de_usuario(&db, id).await?;

    Audit::registrar(
        &db,
        &info,
        "deleted",
        "usuarios",
        id,
        Some(json!(usuario)),
        None,
    )
    .await?;
    Ok(Json(json!({ "message": "Usuario eliminado" })))
}

// PUT /api/usuarios/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Usuarios").await?;
    if !Usuario::restaurar(&db, id).await? {
        return Err(AppError::new(
            StatusCode::NOT_FOUND,
            "No hay un usuario eliminado con ese id",
        ));
    }
    Audit::registrar(&db, &info, "restored", "usuarios", id, None, None).await?;
    Ok(Json(json!({ "message": "Usuario restaurado" })))
}

// PUT /api/usuarios/{id}/reset-password -> vuelve a 123456 y cierra sus sesiones
pub async fn reset_password(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Usuarios").await?;
    if id == yo.usuario_id {
        return Err(invalido("Para tu propia contraseña usa \"Mi perfil\""));
    }
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    let hash = bcrypt::hash(PASSWORD_POR_DEFECTO, 10)?;
    Usuario::actualizar_password(&db, id, &hash, true).await?;
    Token::eliminar_de_usuario(&db, id).await?;

    Audit::registrar(&db, &info, "password_reset", "usuarios", id, None, None).await?;
    Ok(Json(json!({
        "message": format!("Contraseña de {} restablecida a {PASSWORD_POR_DEFECTO}", usuario.username)
    })))
}

// PUT /api/usuarios/{id}/bloqueo -> bloquea o desbloquea
pub async fn bloqueo(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Usuarios").await?;
    if id == yo.usuario_id {
        return Err(invalido("No puedes bloquear tu propio usuario"));
    }
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    let bloqueado = !usuario.bloqueado;
    Usuario::actualizar_bloqueo(&db, id, bloqueado).await?;
    // Al bloquear se cierran todas sus sesiones
    if bloqueado {
        Token::eliminar_de_usuario(&db, id).await?;
    }

    let evento = if bloqueado { "blocked" } else { "unblocked" };
    Audit::registrar(&db, &info, evento, "usuarios", id, None, None).await?;
    Ok(Json(json!({
        "bloqueado": bloqueado,
        "message": if bloqueado { "Usuario bloqueado" } else { "Usuario desbloqueado" }
    })))
}

// POST /api/usuarios/{id}/avatar (multipart, campo "avatar")
pub async fn subir_avatar(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Usuarios").await?;
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    let bytes = archivos::leer_imagen(multipart).await?;
    let nombre = archivos::guardar_avatar(bytes, id).await?;
    Usuario::actualizar_avatar(&db, id, Some(&nombre)).await?;
    archivos::borrar_avatar(usuario.avatar.as_deref());

    Audit::registrar(
        &db,
        &info,
        "avatar_updated",
        "usuarios",
        id,
        Some(json!({ "avatar": usuario.avatar })),
        Some(json!({ "avatar": nombre })),
    )
    .await?;
    Ok(Json(json!({ "avatar": nombre })))
}

// DELETE /api/usuarios/{id}/avatar -> quita la foto
pub async fn quitar_avatar(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Usuarios").await?;
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    Usuario::actualizar_avatar(&db, id, None).await?;
    archivos::borrar_avatar(usuario.avatar.as_deref());
    Audit::registrar(
        &db,
        &info,
        "avatar_removed",
        "usuarios",
        id,
        Some(json!({ "avatar": usuario.avatar })),
        None,
    )
    .await?;
    Ok(Json(json!({ "message": "Foto eliminada" })))
}

// GET /api/permisos -> catálogo completo, en orden
pub async fn permisos(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Gestionar Permisos").await?;
    Ok(Json(Permiso::todos(&db).await?))
}

// GET /api/usuarios/{id}/permisos -> ids asignados
pub async fn permisos_de(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Gestionar Permisos").await?;
    Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Ok(Json(Permiso::ids_de(&db, id).await?))
}

// PUT /api/usuarios/{id}/permisos -> reemplaza los permisos del usuario
pub async fn actualizar_permisos(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(req): Json<PermisosRequest>,
) -> Result<impl IntoResponse, AppError> {
    Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    guardar_permisos(&db, &yo, &info, id, &req.permisos).await?;
    Ok(Json(json!({ "message": "Permisos actualizados" })))
}
