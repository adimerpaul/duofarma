use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::proveedor::{DatosProveedor, Proveedor};
use crate::peticion::InfoPeticion;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Proveedor no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

fn limpiar(valor: Option<String>) -> Option<String> {
    valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn normalizar(mut d: DatosProveedor) -> Result<DatosProveedor, AppError> {
    d.nombre = d.nombre.trim().to_uppercase();
    d.nit = limpiar(d.nit);
    d.telefono = limpiar(d.telefono);
    d.email = limpiar(d.email);
    d.direccion = limpiar(d.direccion);
    d.contacto = limpiar(d.contacto);
    if d.nombre.is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    if d.email.as_deref().is_some_and(|e| !e.contains('@')) {
        return Err(invalido("Email inválido"));
    }
    Ok(d)
}

#[derive(Deserialize)]
pub struct ListarQuery {
    eliminados: Option<bool>,
}

// GET /api/proveedores
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Quien registra compras necesita elegir proveedor
    if yo.exigir(&db, "Ver Proveedores").await.is_err() {
        yo.exigir(&db, "Crear Compras").await?;
    }
    Ok(Json(
        Proveedor::todos(&db, q.eliminados.unwrap_or(false)).await?,
    ))
}

// POST /api/proveedores
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<DatosProveedor>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Proveedores").await?;
    let datos = normalizar(datos)?;
    if Proveedor::nombre_duplicado(&db, &datos.nombre, 0).await? {
        return Err(invalido("Ya existe un proveedor con ese nombre"));
    }
    let id = Proveedor::crear(&db, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "proveedores",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Proveedor creado", "id": id })),
    ))
}

// PUT /api/proveedores/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<DatosProveedor>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Proveedores").await?;
    let antes = Proveedor::buscar(&db, id)
        .await?
        .filter(|p| p.deleted_at.is_none())
        .ok_or_else(no_encontrado)?;
    let datos = normalizar(datos)?;
    if Proveedor::nombre_duplicado(&db, &datos.nombre, id).await? {
        return Err(invalido("Ya existe un proveedor con ese nombre"));
    }
    Proveedor::actualizar(&db, id, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "updated",
        "proveedores",
        id,
        Some(json!(antes)),
        Some(json!(datos)),
    )
    .await?;
    Ok(Json(json!({ "message": "Proveedor actualizado" })))
}

// DELETE /api/proveedores/{id}
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Proveedores").await?;
    if !Proveedor::eliminar(&db, id).await? {
        return Err(no_encontrado());
    }
    Audit::registrar(&db, &info, "deleted", "proveedores", id, None, None).await?;
    Ok(Json(json!({ "message": "Proveedor eliminado" })))
}

// PUT /api/proveedores/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Proveedores").await?;
    if !Proveedor::restaurar(&db, id).await? {
        return Err(no_encontrado());
    }
    Audit::registrar(&db, &info, "restored", "proveedores", id, None, None).await?;
    Ok(Json(json!({ "message": "Proveedor restaurado" })))
}
