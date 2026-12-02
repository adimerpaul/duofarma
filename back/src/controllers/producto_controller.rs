use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::fotos_productos;
use crate::models::audit::Audit;
use crate::models::compra::Compra;
use crate::models::historial;
use crate::models::producto::{
    COLUMNAS_NUMERO, COLUMNAS_TEXTO, DatosProducto, Filtro, Producto, UNIDADES,
};
use crate::peticion::InfoPeticion;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;
use std::collections::HashMap;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Producto no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

// Texto vacío -> NULL, y sin espacios sobrantes
fn limpiar(valor: Option<String>) -> Option<String> {
    valor
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn normalizar(mut d: DatosProducto) -> Result<DatosProducto, AppError> {
    d.nombre = d.nombre.trim().to_uppercase();
    d.unidad = d.unidad.trim().to_uppercase();
    d.codigo = limpiar(d.codigo);
    d.nombre_comun = limpiar(d.nombre_comun);
    d.composicion = limpiar(d.composicion);
    d.marca = limpiar(d.marca);
    d.distribuidora = limpiar(d.distribuidora);
    d.registro_sanitario = limpiar(d.registro_sanitario);
    d.pais_origen = limpiar(d.pais_origen);
    d.descripcion = limpiar(d.descripcion);
    d.precio_compra = (d.precio_compra * 100.0).round() / 100.0;
    d.precio_venta = (d.precio_venta * 100.0).round() / 100.0;

    if d.nombre.is_empty() {
        return Err(invalido("El nombre es requerido"));
    }
    if d.unidad.is_empty() {
        return Err(invalido("La unidad es requerida"));
    }
    if d.precio_compra < 0.0 || d.precio_venta < 0.0 {
        return Err(invalido("Los precios no pueden ser negativos"));
    }
    Ok(d)
}

#[derive(Deserialize)]
pub struct ListarQuery {
    buscar: Option<String>,
    pagina: Option<u64>,
    por_pagina: Option<u64>,
    eliminados: Option<bool>,
    activos: Option<bool>,
    con_stock: Option<bool>,
    generico: Option<bool>, // false -> buscar no mira el nombre genérico (por defecto sí)
    unidades: Option<String>, // separadas por coma: "CAJA,FRASCO"
    orden: Option<String>,  // nombre de columna
    desc: Option<bool>,
    exportar: Option<bool>, // reporte Excel: trae todo lo filtrado en una sola página
    sucursal_id: Option<u64>, // stock de esta sucursal (por defecto la del usuario)
}

// Filtros por columna (como el autofiltro de Excel), leídos de la URL:
// f_<columna>=texto  ·  min_<columna>=n  ·  max_<columna>=n
fn filtros_por_columna(
    params: &HashMap<String, String>,
) -> (
    Vec<(&'static str, String)>,
    Vec<(&'static str, Option<f64>, Option<f64>)>,
) {
    let textos = COLUMNAS_TEXTO
        .iter()
        .filter_map(|(nombre, sql)| {
            params
                .get(&format!("f_{nombre}"))
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .map(|t| (*sql, t.to_string()))
        })
        .collect();
    let numero = |clave: String| {
        params
            .get(&clave)
            .and_then(|v| v.trim().parse::<f64>().ok())
    };
    let rangos = COLUMNAS_NUMERO
        .iter()
        .filter_map(|(nombre, sql)| {
            let (min, max) = (
                numero(format!("min_{nombre}")),
                numero(format!("max_{nombre}")),
            );
            (min.is_some() || max.is_some()).then_some((*sql, min, max))
        })
        .collect();
    (textos, rangos)
}

// GET /api/productos?buscar=&pagina=1&por_pagina=20&activos=true&con_stock=false
//   &f_nombre=para&f_marca=bago&unidades=CAJA,FRASCO&min_stock=1&max_precio_venta=50
//   &orden=precio_venta&desc=true
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ListarQuery>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    // Quien vende o compra necesita buscar productos
    if yo.exigir(&db, "Ver Productos").await.is_err()
        && yo.exigir(&db, "Crear Ventas").await.is_err()
    {
        yo.exigir(&db, "Crear Compras").await?;
    }
    let sucursal_id = yo.sucursal(&db, q.sucursal_id).await?;
    let (textos, rangos) = filtros_por_columna(&params);
    // El reporte completo solo para quien ve el catálogo
    let exportar = q.exportar.unwrap_or(false);
    if exportar {
        yo.exigir(&db, "Ver Productos").await?;
    }
    let tope = if exportar { 20_000 } else { 100 };
    let filtro = Filtro {
        buscar: q.buscar.as_deref().unwrap_or(""),
        eliminados: q.eliminados.unwrap_or(false),
        solo_activos: q.activos.unwrap_or(false),
        con_stock: q.con_stock.unwrap_or(false),
        pagina: q.pagina.unwrap_or(1).max(1),
        por_pagina: q.por_pagina.unwrap_or(20).clamp(1, tope),
        textos,
        unidades: q
            .unidades
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .map(str::to_string)
            .collect(),
        rangos,
        orden: q.orden.as_deref(),
        descendente: q.desc.unwrap_or(false),
        sin_generico: !q.generico.unwrap_or(true),
        sucursal_id: Some(sucursal_id),
    };
    let (datos, total) = Producto::paginar(&db, &filtro).await?;
    Ok(Json(json!({
        "data": datos,
        "total": total,
        "pagina": filtro.pagina,
        "por_pagina": filtro.por_pagina,
    })))
}

// GET /api/productos/unidades
pub async fn unidades() -> impl IntoResponse {
    Json(UNIDADES)
}

#[derive(Deserialize)]
pub struct ParecidosQuery {
    nombre: String,
}

// GET /api/productos/parecidos?nombre=paracetmol 500
// -> hasta 8 productos con nombre parecido y su % de parecido (para no duplicar)
pub async fn parecidos(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<ParecidosQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Productos").await?;
    Ok(Json(
        crate::models::parecidos::buscar(&db, &q.nombre).await?,
    ))
}

#[derive(Deserialize)]
pub struct SucursalQuery {
    sucursal_id: Option<u64>,
}

// GET /api/productos/{id}?sucursal_id=2 -> producto + lotes (compras) de donde
// sale su stock en esa sucursal (por defecto la del usuario)
pub async fn show(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
    Query(q): Query<SucursalQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Productos").await?;
    let sucursal_id = yo.sucursal(&db, q.sucursal_id).await?;
    let producto = Producto::buscar_en_sucursal(&db, id, Some(sucursal_id))
        .await?
        .ok_or_else(no_encontrado)?;
    let lotes = Compra::lotes_de_producto(&db, id, sucursal_id).await?;
    Ok(Json(json!({ "producto": producto, "lotes": lotes })))
}

// POST /api/productos
pub async fn store(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Json(datos): Json<DatosProducto>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Crear Productos").await?;
    let datos = normalizar(datos)?;
    if let Some(codigo) = &datos.codigo
        && Producto::codigo_duplicado(&db, codigo, 0).await?
    {
        return Err(invalido("Ya existe un producto con ese código"));
    }
    let id = Producto::crear(&db, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "created",
        "productos",
        id,
        None,
        Some(json!(datos)),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": "Producto creado", "id": id })),
    ))
}

// PUT /api/productos/{id}
pub async fn update(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<DatosProducto>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Productos").await?;
    let antes = Producto::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    let datos = normalizar(datos)?;
    if let Some(codigo) = &datos.codigo
        && Producto::codigo_duplicado(&db, codigo, id).await?
    {
        return Err(invalido("Ya existe un producto con ese código"));
    }
    Producto::actualizar(&db, id, &datos).await?;
    Audit::registrar(
        &db,
        &info,
        "updated",
        "productos",
        id,
        Some(json!(antes)),
        Some(json!(datos)),
    )
    .await?;
    Ok(Json(json!({ "message": "Producto actualizado" })))
}

// POST /api/productos/{id}/imagen (multipart, campo "imagen")
pub async fn subir_imagen(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Productos").await?;
    let producto = Producto::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    let bytes = fotos_productos::leer(multipart).await?;
    let nombre = fotos_productos::guardar(bytes, id).await?;
    Producto::actualizar_imagen(&db, id, Some(&nombre)).await?;
    fotos_productos::borrar(producto.imagen.as_deref());
    Audit::registrar(
        &db,
        &info,
        "image_updated",
        "productos",
        id,
        Some(json!({ "imagen": producto.imagen })),
        Some(json!({ "imagen": nombre })),
    )
    .await?;
    Ok(Json(
        json!({ "message": "Foto actualizada", "imagen": nombre }),
    ))
}

// DELETE /api/productos/{id}/imagen
pub async fn quitar_imagen(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Productos").await?;
    let producto = Producto::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Producto::actualizar_imagen(&db, id, None).await?;
    fotos_productos::borrar(producto.imagen.as_deref());
    Audit::registrar(
        &db,
        &info,
        "image_removed",
        "productos",
        id,
        Some(json!({ "imagen": producto.imagen })),
        None,
    )
    .await?;
    Ok(Json(json!({ "message": "Foto eliminada" })))
}

// DELETE /api/productos/{id} -> soft delete
pub async fn destroy(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Productos").await?;
    if !Producto::eliminar(&db, id).await? {
        return Err(no_encontrado());
    }
    Audit::registrar(&db, &info, "deleted", "productos", id, None, None).await?;
    Ok(Json(json!({ "message": "Producto eliminado" })))
}

// PUT /api/productos/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Eliminar Productos").await?;
    if Producto::buscar_con_eliminados(&db, id).await?.is_none() {
        return Err(no_encontrado());
    }
    if !Producto::restaurar(&db, id).await? {
        return Err(invalido("El producto no está eliminado"));
    }
    Audit::registrar(&db, &info, "restored", "productos", id, None, None).await?;
    Ok(Json(json!({ "message": "Producto restaurado" })))
}

#[derive(Deserialize)]
pub struct PreciosRequest {
    precio_compra: f64,
    precio_venta: f64,
}

// PUT /api/productos/{id}/precios -> cambio rápido desde la tabla
pub async fn precios(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(p): Json<PreciosRequest>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Editar Productos").await?;
    let antes = Producto::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    if p.precio_compra < 0.0 || p.precio_venta < 0.0 {
        return Err(invalido("Los precios no pueden ser negativos"));
    }
    let compra = (p.precio_compra * 100.0).round() / 100.0;
    let venta = (p.precio_venta * 100.0).round() / 100.0;
    Producto::actualizar_precios(&db, id, compra, venta).await?;
    Audit::registrar(
        &db,
        &info,
        "prices_updated",
        "productos",
        id,
        Some(json!({ "precio_compra": antes.precio_compra, "precio_venta": antes.precio_venta })),
        Some(json!({ "precio_compra": compra, "precio_venta": venta })),
    )
    .await?;
    Ok(Json(
        json!({ "message": "Precios actualizados", "precio_compra": compra, "precio_venta": venta }),
    ))
}

// GET /api/productos/{id}/historial -> cuándo se compró y cuándo se vendió.
// Cada pestaña se llena solo si el usuario puede ver compras / ventas.
pub async fn historial(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Productos").await?;
    let producto = Producto::buscar_con_eliminados(&db, id)
        .await?
        .ok_or_else(no_encontrado)?;
    // Con "Todas las Sucursales" se ve todo; si no, solo lo de su sucursal
    let sucursal_id = if yo.todas_las_sucursales(&db).await? {
        None
    } else {
        Some(yo.sucursal(&db, None).await?)
    };
    let compras = if yo.exigir(&db, "Ver Compras").await.is_ok() {
        Some(historial::compras_de(&db, id, sucursal_id).await?)
    } else {
        None
    };
    let ventas = if yo.exigir(&db, "Ver Ventas").await.is_ok() {
        Some(historial::ventas_de(&db, id, sucursal_id).await?)
    } else {
        None
    };
    Ok(Json(
        json!({ "producto": producto, "compras": compras, "ventas": ventas }),
    ))
}
