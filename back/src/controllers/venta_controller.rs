use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::cliente::Cliente;
use crate::models::compra::Compra;
use crate::models::venta::{
    NuevaVenta, NuevoMovimiento, TIPOS_MOVIMIENTO, TIPOS_PAGO, Venta, redondear,
};
use crate::peticion::InfoPeticion;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use chrono::{Local, NaiveDate};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrada() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Venta no encontrada")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

#[derive(Deserialize)]
pub struct ListarQuery {
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    sucursal_id: Option<u64>, // vacío = todas (solo con "Todas las Sucursales")
}

// Una venta de otra sucursal solo la ve / anula quien tiene "Todas las Sucursales"
async fn exigir_sucursal_de(
    db: &MySqlPool,
    yo: &UsuarioAuth,
    venta: &Venta,
) -> Result<(), AppError> {
    if let Some(s) = venta.sucursal_id {
        yo.sucursal(db, Some(s)).await?;
    }
    Ok(())
}

// GET /api/ventas?desde=2026-11-01&hasta=2026-11-30&sucursal_id=1 (por defecto: hoy)
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Ventas").await?;
    // Sin sucursal: todas si tiene el permiso; si no, la suya
    let sucursal_id = match q.sucursal_id.filter(|&s| s > 0) {
        None if yo.todas_las_sucursales(&db).await? => None,
        pedida => Some(yo.sucursal(&db, pedida).await?),
    };
    let hoy = Local::now().date_naive();
    let hasta = q.hasta.unwrap_or(hoy);
    let desde = q.desde.unwrap_or(hasta);
    Ok(Json(
        Venta::entre_fechas(&db, desde, hasta, sucursal_id).await?,
    ))
}

// GET /api/ventas/{id} -> cabecera + detalle
pub async fn show(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Ventas").await?;
    let venta = Venta::buscar(&db, id).await?.ok_or_else(no_encontrada)?;
    exigir_sucursal_de(&db, &yo, &venta).await?;
    let detalles = Venta::detalles(&db, id).await?;
    Ok(Json(json!({ "venta": venta, "detalles": detalles })))
}

// POST /api/ventas
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(mut datos): Json<NuevaVenta>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Ventas").await?;
    let sucursal_id = yo.sucursal(&db, datos.sucursal_id).await?;
    datos.sucursal_id = Some(sucursal_id);
    datos.tipo_pago = datos.tipo_pago.trim().to_uppercase();
    if !TIPOS_PAGO.contains(&datos.tipo_pago.as_str()) {
        return Err(invalido("Tipo de pago inválido (EFECTIVO, QR o MIXTO)"));
    }
    if datos.detalles.is_empty() {
        return Err(invalido("Agregue al menos un producto a la venta"));
    }
    if datos.detalles.iter().any(|d| d.cantidad <= 0) {
        return Err(invalido("La cantidad de cada producto debe ser mayor a 0"));
    }
    if datos
        .detalles
        .iter()
        .any(|d| d.precio_venta.is_some_and(|p| !p.is_finite() || p < 0.0))
    {
        return Err(invalido("El precio de venta no puede ser negativo"));
    }

    // Cliente: S/N, uno existente (por CI/NIT) o uno nuevo
    let (cliente_id, nombre) = Cliente::para_venta(
        &db,
        datos.cliente_ci_nit.as_deref(),
        datos.cliente_nombre.as_deref(),
        datos.cliente_email.as_deref(),
    )
    .await?;
    datos.cliente_id = Some(cliente_id);
    datos.cliente = Some(nombre);

    // Cambiar el precio de catálogo desde la venta requiere "Editar Productos"
    let pide_actualizar = datos
        .detalles
        .iter()
        .any(|d| d.actualizar_precio && d.precio_venta.is_some());
    if pide_actualizar {
        yo.exigir(&db, "Editar Productos").await?;
    }

    let hoy = Local::now().date_naive();
    let (id, total, efectivo, qr) =
        Venta::crear(&db, yo.usuario_id, sucursal_id, hoy, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "ventas",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;

    // Precios cambiados al vender que quedan para la próxima venta
    let mut precios_actualizados = 0;
    for d in datos.detalles.iter().filter(|d| d.actualizar_precio) {
        let Some(nuevo) = d.precio_venta.map(redondear) else {
            continue;
        };
        if let Some(anterior) = Venta::actualizar_precio_producto(&db, d.producto_id, nuevo).await?
        {
            precios_actualizados += 1;
            Audit::registrar(
                &db,
                &info,
                "price_updated",
                "productos",
                d.producto_id,
                Some(json!({ "precio_venta": anterior })),
                Some(json!({ "precio_venta": nuevo, "venta_id": id })),
            )
            .await?;
        }
    }
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Venta registrada",
            "precios_actualizados": precios_actualizados,
            "id": id,
            "total": total,
            "monto_efectivo": efectivo,
            "monto_qr": qr,
        })),
    ))
}

// POST /api/ventas/movimientos -> ingreso o egreso de caja (sin productos)
pub async fn store_movimiento(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(mut m): Json<NuevoMovimiento>,
) -> Result<impl IntoResponse, AppError> {
    m.tipo = m.tipo.trim().to_uppercase();
    m.tipo_pago = m.tipo_pago.trim().to_uppercase();
    match m.tipo.as_str() {
        "INGRESO" => yo.exigir(&db, "Registrar Ingresos").await?,
        "EGRESO" => yo.exigir(&db, "Registrar Egresos").await?,
        _ => return Err(invalido("Tipo inválido (INGRESO o EGRESO)")),
    }
    let sucursal_id = yo.sucursal(&db, m.sucursal_id).await?;
    m.sucursal_id = Some(sucursal_id);
    debug_assert!(TIPOS_MOVIMIENTO.contains(&m.tipo.as_str()));
    if m.concepto.trim().is_empty() {
        return Err(invalido(
            "Escriba el concepto (ej. pago de luz, venta de cartones)",
        ));
    }
    if !m.monto.is_finite() || m.monto <= 0.0 {
        return Err(invalido("El monto debe ser mayor a 0"));
    }
    if !TIPOS_PAGO.contains(&m.tipo_pago.as_str()) {
        return Err(invalido("Tipo de pago inválido (EFECTIVO, QR o MIXTO)"));
    }

    let hoy = Local::now().date_naive();
    let (id, efectivo, qr) =
        Venta::crear_movimiento(&db, yo.usuario_id, sucursal_id, hoy, &m).await?;
    Audit::registrar(&db, &info, "created", "ventas", id, None, Some(json!(m))).await?;

    let texto = if m.tipo == "INGRESO" {
        "Ingreso registrado"
    } else {
        "Egreso registrado"
    };
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": texto, "id": id, "monto_efectivo": efectivo, "monto_qr": qr })),
    ))
}

// PUT /api/ventas/{id}/anular -> el stock vuelve a los lotes
pub async fn anular(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Anular Ventas").await?;
    let venta = Venta::buscar(&db, id).await?.ok_or_else(no_encontrada)?;
    exigir_sucursal_de(&db, &yo, &venta).await?;
    if !Venta::anular(&db, id).await? {
        return Err(invalido("Ya está anulado"));
    }
    Audit::registrar(
        &db,
        &info,
        "cancelled",
        "ventas",
        id,
        Some(json!({ "estado": "ACTIVO" })),
        Some(json!({ "estado": "ANULADO" })),
    )
    .await?;
    let texto = match venta.tipo.as_str() {
        "INGRESO" => "Ingreso anulado",
        "EGRESO" => "Egreso anulado",
        _ => "Venta anulada",
    };
    Ok(Json(json!({ "message": texto })))
}

#[derive(Deserialize)]
pub struct LotesQuery {
    sucursal_id: Option<u64>, // por defecto la del usuario
}

// GET /api/ventas/lotes/{producto_id}?sucursal_id=1 -> lotes con stock en la
// sucursal, para elegir de cuál vender
pub async fn lotes(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(producto_id): Path<u64>,
    Query(q): Query<LotesQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Ventas").await?;
    let sucursal_id = yo.sucursal(&db, q.sucursal_id).await?;
    Ok(Json(
        Compra::lotes_con_stock(&db, producto_id, sucursal_id).await?,
    ))
}
