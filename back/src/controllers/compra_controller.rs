use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::compra::{Compra, LoteVencimiento, NuevaCompra, productos_existen};
use crate::models::proveedor::Proveedor;
use crate::peticion::InfoPeticion;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use chrono::{Duration, Local, NaiveDate};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrada() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Compra no encontrada")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

fn limpiar(valor: Option<String>) -> Option<String> {
    valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

#[derive(Deserialize)]
pub struct ListarQuery {
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    sucursal_id: Option<u64>, // por defecto la del usuario
}

// GET /api/compras?desde=2026-11-01&hasta=2026-11-30&sucursal_id=1 (por defecto: últimos 30 días)
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Compras").await?;
    let sucursal_id = yo.sucursal(&db, q.sucursal_id).await?;
    let hoy = Local::now().date_naive();
    let hasta = q.hasta.unwrap_or(hoy);
    let desde = q.desde.unwrap_or(hasta - Duration::days(30));
    Ok(Json(
        Compra::entre_fechas(&db, desde, hasta, sucursal_id).await?,
    ))
}

// GET /api/compras/{id} -> cabecera + detalle
pub async fn show(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Compras").await?;
    let compra = Compra::buscar(&db, id).await?.ok_or_else(no_encontrada)?;
    yo.sucursal(&db, Some(compra.sucursal_id)).await?; // de otra sucursal: solo con permiso
    let detalles = Compra::detalles(&db, id).await?;
    Ok(Json(json!({ "compra": compra, "detalles": detalles })))
}

// POST /api/compras
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(mut datos): Json<NuevaCompra>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Compras").await?;
    let sucursal_id = yo.sucursal(&db, datos.sucursal_id).await?;
    datos.sucursal_id = Some(sucursal_id);
    if let Some(proveedor_id) = datos.proveedor_id
        && !Proveedor::existe(&db, proveedor_id).await?
    {
        return Err(invalido("El proveedor no existe o fue eliminado"));
    }
    datos.nro_factura = limpiar(datos.nro_factura);
    datos.observacion = limpiar(datos.observacion);

    if datos.detalles.is_empty() {
        return Err(invalido("Agregue al menos un producto a la compra"));
    }
    for d in &mut datos.detalles {
        d.lote = limpiar(d.lote.take());
        if d.cantidad <= 0 {
            return Err(invalido("La cantidad de cada producto debe ser mayor a 0"));
        }
        if d.precio_compra < 0.0 || d.precio_venta < 0.0 {
            return Err(invalido("Los precios no pueden ser negativos"));
        }
        d.precio_compra = (d.precio_compra * 100.0).round() / 100.0;
        d.precio_venta = (d.precio_venta * 100.0).round() / 100.0;
    }
    let ids: Vec<u64> = datos.detalles.iter().map(|d| d.producto_id).collect();
    if !productos_existen(&db, &ids).await? {
        return Err(invalido("Uno de los productos no existe o fue eliminado"));
    }

    let (id, total) = Compra::crear(&db, yo.usuario_id, sucursal_id, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "compras",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Compra registrada", "id": id, "total": total })),
    ))
}

// PUT /api/compras/{id}/anular -> su stock deja de contar
pub async fn anular(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Anular Compras").await?;
    let compra = Compra::buscar(&db, id).await?.ok_or_else(no_encontrada)?;
    yo.sucursal(&db, Some(compra.sucursal_id)).await?;
    if compra.estado != "ACTIVO" {
        return Err(invalido("La compra ya está anulada"));
    }
    if Compra::tiene_ventas(&db, id).await? {
        return Err(invalido(
            "No se puede anular: parte de esta compra ya fue vendida",
        ));
    }
    Compra::anular(&db, id).await?;
    Audit::registrar(
        &db,
        &info,
        "cancelled",
        "compras",
        id,
        Some(json!({ "estado": "ACTIVO" })),
        Some(json!({ "estado": "ANULADO" })),
    )
    .await?;
    Ok(Json(json!({ "message": "Compra anulada" })))
}

#[derive(Deserialize)]
pub struct VencimientosQuery {
    tipo: Option<String>,     // "por_vencer" (por defecto) | "vencidos"
    dias: Option<i64>,        // ventana para "por_vencer" (por defecto 90)
    sucursal_id: Option<u64>, // por defecto la del usuario
}

// GET /api/vencimientos?tipo=por_vencer&dias=90&sucursal_id=1
// Lotes con stock de la sucursal que ya vencieron o vencen pronto
pub async fn vencimientos(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<VencimientosQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Vencimientos").await?;
    let sucursal_id = yo.sucursal(&db, q.sucursal_id).await?;
    let vencidos = q.tipo.as_deref() == Some("vencidos");
    let dias = q.dias.unwrap_or(90).clamp(1, 730);
    Ok(Json(
        LoteVencimiento::listar(&db, sucursal_id, vencidos, dias).await?,
    ))
}
