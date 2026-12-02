// Historial de un producto: en qué compras entró y en qué ventas salió.
use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Cuántos movimientos se muestran como máximo (los más recientes)
const LIMITE: u32 = 500;

#[derive(Serialize, FromRow)]
pub struct CompraDeProducto {
    pub detalle_id: u64,
    pub compra_id: u64,
    pub fecha: NaiveDate,
    pub created_at: NaiveDateTime,
    pub proveedor: Option<String>,
    pub nro_factura: Option<String>,
    pub usuario: Option<String>,
    pub sucursal: Option<String>,
    pub cantidad: i32,
    pub cantidad_vendida: i32,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub subtotal: f64,
    pub lote: Option<String>,
    pub fecha_vencimiento: Option<NaiveDate>,
    pub estado: String,
}

// Una venta del producto (si salió de varios lotes, se suma en una fila)
#[derive(Serialize, FromRow)]
pub struct VentaDeProducto {
    pub venta_id: u64,
    pub fecha: NaiveDate,
    pub created_at: NaiveDateTime,
    pub cliente: String,
    pub usuario: Option<String>,
    pub sucursal: Option<String>,
    pub cantidad: i64,
    pub precio_venta: f64,
    pub subtotal: f64,
    pub costo: f64, // cantidad × precio de compra de los lotes
    pub estado: String,
}

// sucursal_id: Some -> solo lo de esa sucursal; None -> de todas
pub async fn compras_de(
    db: &MySqlPool,
    producto_id: u64,
    sucursal_id: Option<u64>,
) -> Result<Vec<CompraDeProducto>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.id AS detalle_id, d.compra_id, c.fecha, c.created_at, pr.nombre AS proveedor,
                c.nro_factura, u.nombre AS usuario, s.nombre AS sucursal,
                d.cantidad, d.cantidad_vendida,
                CAST(d.precio_compra AS DOUBLE) AS precio_compra,
                CAST(d.precio_venta AS DOUBLE)  AS precio_venta,
                CAST(d.subtotal AS DOUBLE)      AS subtotal,
                d.lote, d.fecha_vencimiento, c.estado
         FROM detalle_compras d
         JOIN compras c          ON c.id = d.compra_id
         LEFT JOIN proveedores pr ON pr.id = c.proveedor_id
         LEFT JOIN usuarios u    ON u.id = c.usuario_id
         LEFT JOIN sucursales s  ON s.id = c.sucursal_id
         WHERE d.producto_id = ? AND (? IS NULL OR c.sucursal_id = ?)
         ORDER BY c.fecha DESC, d.id DESC
         LIMIT ?",
    )
    .bind(producto_id)
    .bind(sucursal_id)
    .bind(sucursal_id)
    .bind(LIMITE)
    .fetch_all(db)
    .await
}

pub async fn ventas_de(
    db: &MySqlPool,
    producto_id: u64,
    sucursal_id: Option<u64>,
) -> Result<Vec<VentaDeProducto>, sqlx::Error> {
    sqlx::query_as(
        "SELECT v.id AS venta_id, v.fecha, v.created_at, v.cliente, u.nombre AS usuario,
                s.nombre AS sucursal,
                CAST(SUM(d.cantidad) AS SIGNED)                    AS cantidad,
                CAST(MAX(d.precio_venta) AS DOUBLE)                AS precio_venta,
                CAST(SUM(d.subtotal) AS DOUBLE)                    AS subtotal,
                CAST(SUM(d.cantidad * d.precio_compra) AS DOUBLE)  AS costo,
                v.estado
         FROM detalle_ventas d
         JOIN ventas v          ON v.id = d.venta_id
         LEFT JOIN usuarios u   ON u.id = v.usuario_id
         LEFT JOIN sucursales s ON s.id = v.sucursal_id
         WHERE d.producto_id = ? AND (? IS NULL OR v.sucursal_id = ?)
         GROUP BY v.id, v.fecha, v.created_at, v.cliente, u.nombre, s.nombre, v.estado
         ORDER BY v.id DESC
         LIMIT ?",
    )
    .bind(producto_id)
    .bind(sucursal_id)
    .bind(sucursal_id)
    .bind(LIMITE)
    .fetch_all(db)
    .await
}
