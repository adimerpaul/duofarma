use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::sucursal::{DatosSucursal, Sucursal};
use crate::peticion::InfoPeticion;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrada() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Sucursal no encontrada")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

fn limpiar(valor: Option<String>) -> Option<String> {
    valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn normalizar(mut d: DatosSucursal) -> Result<DatosSucursal, AppError> {
    d.nombre = d.nombre.trim().to_uppercase();
    d.direccion = limpiar(d.direccion);
    d.telefono = limpiar(d.telefono);
    d.color = limpiar(d.color).map(|c| c.to_uppercase());
    if d.nombre.is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    // Color: #RRGGBB
    if let Some(c) = &d.color
        && !(c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()))
    {
        return Err(invalido("El color debe tener el formato #RRGGBB"));
    }
    Ok(d)
}

#[derive(Deserialize)]
pub struct ListarQuery {
    eliminadas: Option<bool>,
}

// GET /api/sucursales
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Quien administra usuarios o ve ventas necesita la lista para elegir/filtrar
    if yo.exigir(&db, "Ver Sucursales").await.is_err()
        && yo.exigir(&db, "Ver Usuarios").await.is_err()
    {
        yo.exigir(&db, "Ver Ventas").await?;
    }
    Ok(Json(
        Sucursal::todas(&db, q.eliminadas.unwrap_or(false)).await?,
    ))
}

// POST /api/sucursales
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<DatosSucursal>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Sucursales").await?;
    let datos = normalizar(datos)?;
    if Sucursal::nombre_duplicado(&db, &datos.nombre, 0).await? {
        return Err(invalido("Ya existe una sucursal con ese nombre"));
    }
    let id = Sucursal::crear(&db, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "sucursales",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Sucursal creada", "id": id })),
    ))
}

// PUT /api/sucursales/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<DatosSucursal>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Sucursales").await?;
    let antes = Sucursal::buscar(&db, id)
        .await?
        .filter(|s| s.deleted_at.is_none())
        .ok_or_else(no_encontrada)?;
    let datos = normalizar(datos)?;
    if Sucursal::nombre_duplicado(&db, &datos.nombre, id).await? {
        return Err(invalido("Ya existe una sucursal con ese nombre"));
    }
    if !datos.activo && antes.usuarios > 0 {
        return Err(invalido(
            "No se puede desactivar: tiene usuarios asignados. Muévelos a otra sucursal primero.",
        ));
    }
    Sucursal::actualizar(&db, id, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "updated",
        "sucursales",
        id,
        Some(json!(antes)),
        Some(json!(datos)),
    )
    .await?;
    Ok(Json(json!({ "message": "Sucursal actualizada" })))
}

// DELETE /api/sucursales/{id}
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Sucursales").await?;
    let sucursal = Sucursal::buscar(&db, id).await?.ok_or_else(no_encontrada)?;
    if sucursal.usuarios > 0 {
        return Err(invalido(
            "No se puede eliminar: tiene usuarios asignados. Muévelos a otra sucursal primero.",
        ));
    }
    if !Sucursal::eliminar(&db, id).await? {
        return Err(no_encontrada());
    }
    Audit::registrar(&db, &info, "deleted", "sucursales", id, None, None).await?;
    Ok(Json(json!({ "message": "Sucursal eliminada" })))
}

// PUT /api/sucursales/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Sucursales").await?;
    if !Sucursal::restaurar(&db, id).await? {
        return Err(no_encontrada());
    }
    Audit::registrar(&db, &info, "restored", "sucursales", id, None, None).await?;
    Ok(Json(json!({ "message": "Sucursal restaurada" })))
}
