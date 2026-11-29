use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::cliente::{CI_SN, Cliente, DatosCliente};
use crate::peticion::InfoPeticion;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Cliente no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

fn limpiar(valor: Option<String>) -> Option<String> {
    valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn normalizar(mut d: DatosCliente) -> Result<DatosCliente, AppError> {
    d.nombre = d.nombre.trim().to_uppercase();
    d.ci_nit = limpiar(d.ci_nit);
    d.telefono = limpiar(d.telefono);
    d.email = limpiar(d.email);
    d.direccion = limpiar(d.direccion);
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
    buscar: Option<String>,
    eliminados: Option<bool>,
    limite: Option<u64>,
}

// GET /api/clientes?buscar=juan&limite=100
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Quien vende necesita buscar al cliente
    if yo.exigir(&db, "Ver Clientes").await.is_err() {
        yo.exigir(&db, "Crear Ventas").await?;
    }
    Ok(Json(
        Cliente::buscar_texto(
            &db,
            q.buscar.as_deref().unwrap_or(""),
            q.eliminados.unwrap_or(false),
            q.limite.unwrap_or(100).clamp(1, 500),
        )
        .await?,
    ))
}

// POST /api/clientes (también desde la venta, para registrar al cliente al cobrar)
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<DatosCliente>,
) -> Result<impl IntoResponse, AppError> {
    if yo.exigir(&db, "Crear Clientes").await.is_err() {
        yo.exigir(&db, "Crear Ventas").await?;
    }
    let datos = normalizar(datos)?;
    if let Some(ci) = &datos.ci_nit
        && Cliente::ci_nit_duplicado(&db, ci, 0).await?
    {
        return Err(invalido("Ya existe un cliente con ese CI/NIT"));
    }
    let id = Cliente::crear(&db, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "clientes",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;
    let cliente = Cliente::buscar(&db, id).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Cliente creado", "id": id, "cliente": cliente })),
    ))
}

// PUT /api/clientes/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<DatosCliente>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Clientes").await?;
    let antes = Cliente::buscar(&db, id)
        .await?
        .filter(|c| c.deleted_at.is_none())
        .ok_or_else(no_encontrado)?;
    if antes.ci_nit.as_deref() == Some(CI_SN) {
        return Err(invalido("El cliente S/N no se puede editar"));
    }
    let datos = normalizar(datos)?;
    if let Some(ci) = &datos.ci_nit
        && Cliente::ci_nit_duplicado(&db, ci, id).await?
    {
        return Err(invalido("Ya existe un cliente con ese CI/NIT"));
    }
    Cliente::actualizar(&db, id, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "updated",
        "clientes",
        id,
        Some(json!(antes)),
        Some(json!(datos)),
    )
    .await?;
    Ok(Json(json!({ "message": "Cliente actualizado" })))
}

// DELETE /api/clientes/{id}
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Clientes").await?;
    if Cliente::buscar(&db, id)
        .await?
        .is_some_and(|c| c.ci_nit.as_deref() == Some(CI_SN))
    {
        return Err(invalido("El cliente S/N no se puede eliminar"));
    }
    if !Cliente::eliminar(&db, id).await? {
        return Err(no_encontrado());
    }
    Audit::registrar(&db, &info, "deleted", "clientes", id, None, None).await?;
    Ok(Json(json!({ "message": "Cliente eliminado" })))
}

// PUT /api/clientes/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Clientes").await?;
    if !Cliente::restaurar(&db, id).await? {
        return Err(no_encontrado());
    }
    Audit::registrar(&db, &info, "restored", "clientes", id, None, None).await?;
    Ok(Json(json!({ "message": "Cliente restaurado" })))
}
