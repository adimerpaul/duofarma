use crate::errors::AppError;
use axum::http::StatusCode;
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

pub const TIPOS_PAGO: [&str; 3] = ["EFECTIVO", "QR", "MIXTO"];

// Ingresos y egresos de caja que no son venta de productos
pub const TIPOS_MOVIMIENTO: [&str; 2] = ["INGRESO", "EGRESO"];

// Cabecera de una venta, ingreso o egreso (con el nombre de quien lo registró)
#[derive(Serialize, FromRow)]
pub struct Venta {
    pub id: u64,
    pub tipo: String, // VENTA | INGRESO | EGRESO
    pub usuario_id: u64,
    pub usuario: Option<String>,
    pub sucursal_id: Option<u64>, // sucursal donde se registró
    pub sucursal: Option<String>,
    pub cliente_id: Option<u64>,
    pub cliente: String,
    pub concepto: Option<String>,
    pub cliente_ci_nit: Option<String>,
    pub fecha: NaiveDate,
    pub total: f64,
    pub tipo_pago: String,
    pub monto_efectivo: f64,
    pub monto_qr: f64,
    pub estado: String,
    pub items: i64,
    pub created_at: NaiveDateTime,
}

// Un renglón de la venta (un lote de un producto)
#[derive(Serialize, FromRow)]
pub struct DetalleVenta {
    pub id: u64,
    pub venta_id: u64,
    pub producto_id: u64,
    pub producto: String,
    pub unidad: String,
    pub imagen: Option<String>,
    pub detalle_compra_id: Option<u64>, // None = vendido sin stock
    pub lote: Option<String>,
    pub fecha_vencimiento: Option<NaiveDate>,
    pub cantidad: i32,
    pub precio_venta: f64,
    pub precio_compra: f64,
    pub subtotal: f64,
}

#[derive(Deserialize, Serialize)]
pub struct NuevoDetalle {
    pub producto_id: u64,
    pub cantidad: i32,
    // Precio cambiado al vender (solo para esta venta). Si no viene, el del catálogo.
    pub precio_venta: Option<f64>,
    // true -> ese precio queda como el nuevo precio de venta del producto
    // (para la próxima venta). Requiere "Editar Productos".
    #[serde(default)]
    pub actualizar_precio: bool,
    // Lote elegido al vender: se descuenta primero de él y lo que no alcance sale
    // de los demás lotes (el que vence primero). None = automático.
    #[serde(default)]
    pub detalle_compra_id: Option<u64>,
}

#[derive(Deserialize, Serialize)]
pub struct NuevaVenta {
    // Datos del cliente: CI/NIT vacío o "0" -> S/N. Si el CI/NIT no existe,
    // se registra; si existe, se actualiza su nombre.
    pub cliente_ci_nit: Option<String>,
    pub cliente_nombre: Option<String>,
    pub cliente_email: Option<String>,
    // Sucursal donde se vende (y de cuyo stock sale). Por defecto la del usuario.
    pub sucursal_id: Option<u64>,
    // No vienen del navegador: el controlador los resuelve
    #[serde(skip_deserializing)]
    pub cliente_id: Option<u64>,
    #[serde(skip_deserializing)]
    pub cliente: Option<String>,
    pub tipo_pago: String,
    // Solo se usan en MIXTO; en EFECTIVO o QR el monto es el total
    pub monto_efectivo: Option<f64>,
    pub monto_qr: Option<f64>,
    pub detalles: Vec<NuevoDetalle>,
}

// Ingreso o egreso de caja (sin productos)
#[derive(Deserialize, Serialize)]
pub struct NuevoMovimiento {
    pub tipo: String,            // INGRESO | EGRESO
    pub concepto: String,        // ej. "Venta de cartones", "Pago de luz"
    pub persona: Option<String>, // de quién se recibe / a quién se paga
    pub monto: f64,
    pub tipo_pago: String, // EFECTIVO | QR | MIXTO
    pub monto_efectivo: Option<f64>,
    pub monto_qr: Option<f64>,
    // Sucursal de la caja (por defecto la del usuario)
    pub sucursal_id: Option<u64>,
}

const SELECT: &str = "
    SELECT v.id, v.tipo, v.usuario_id, u.nombre AS usuario, v.sucursal_id, s.nombre AS sucursal,
           v.cliente_id, v.cliente, v.concepto,
           cl.ci_nit AS cliente_ci_nit, v.fecha,
           CAST(v.total AS DOUBLE) AS total, v.tipo_pago,
           CAST(v.monto_efectivo AS DOUBLE) AS monto_efectivo,
           CAST(v.monto_qr AS DOUBLE) AS monto_qr,
           v.estado,
           (SELECT COUNT(DISTINCT d.producto_id) FROM detalle_ventas d WHERE d.venta_id = v.id) AS items,
           v.created_at
    FROM ventas v
    LEFT JOIN usuarios u ON u.id = v.usuario_id
    LEFT JOIN sucursales s ON s.id = v.sucursal_id
    LEFT JOIN clientes cl ON cl.id = v.cliente_id";

const SELECT_DETALLE: &str = "
    SELECT d.id, d.venta_id, d.producto_id, p.nombre AS producto, p.unidad, p.imagen,
           d.detalle_compra_id, dc.lote, dc.fecha_vencimiento, d.cantidad,
           CAST(d.precio_venta AS DOUBLE)  AS precio_venta,
           CAST(d.precio_compra AS DOUBLE) AS precio_compra,
           CAST(d.subtotal AS DOUBLE)      AS subtotal
    FROM detalle_ventas d
    JOIN productos p        ON p.id = d.producto_id
    LEFT JOIN detalle_compras dc ON dc.id = d.detalle_compra_id";

pub fn redondear(valor: f64) -> f64 {
    (valor * 100.0).round() / 100.0
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

impl Venta {
    // Ventas entre dos fechas (de una sucursal o de todas), la más reciente primero
    pub async fn entre_fechas(
        db: &MySqlPool,
        desde: NaiveDate,
        hasta: NaiveDate,
        sucursal_id: Option<u64>,
    ) -> Result<Vec<Venta>, sqlx::Error> {
        let por_sucursal = if sucursal_id.is_some() {
            " AND v.sucursal_id = ?"
        } else {
            ""
        };
        let sql =
            format!("{SELECT} WHERE v.fecha BETWEEN ? AND ?{por_sucursal} ORDER BY v.id DESC");
        let mut q = sqlx::query_as(&sql).bind(desde).bind(hasta);
        if let Some(s) = sucursal_id {
            q = q.bind(s);
        }
        q.fetch_all(db).await
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Venta>, sqlx::Error> {
        sqlx::query_as(&format!("{SELECT} WHERE v.id = ?"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    pub async fn detalles(db: &MySqlPool, venta_id: u64) -> Result<Vec<DetalleVenta>, sqlx::Error> {
        sqlx::query_as(&format!(
            "{SELECT_DETALLE} WHERE d.venta_id = ? ORDER BY d.id"
        ))
        .bind(venta_id)
        .fetch_all(db)
        .await
    }

    // Guarda la venta en una transacción. El precio sale del producto y el stock
    // se descuenta primero del lote elegido (si se eligió) y luego de los lotes
    // que vencen primero (los sin vencimiento al final).
    // Si no alcanza (o no hay stock), el resto se vende igual sin lote.
    // Los lotes se bloquean (FOR UPDATE) para que dos ventas a la vez no vendan
    // el mismo stock. Devuelve (id, total, monto_efectivo, monto_qr).
    pub async fn crear(
        db: &MySqlPool,
        usuario_id: u64,
        sucursal_id: u64,
        fecha: NaiveDate,
        datos: &NuevaVenta,
    ) -> Result<(u64, f64, f64, f64), AppError> {
        let mut tx = db.begin().await?;

        // Precio (el cambiado al vender o el del catálogo) y costo de cada renglón
        let mut renglones = Vec::with_capacity(datos.detalles.len());
        for d in &datos.detalles {
            let fila: Option<(f64, f64)> = sqlx::query_as(
                "SELECT CAST(precio_venta AS DOUBLE), CAST(precio_compra AS DOUBLE) FROM productos
                 WHERE id = ? AND deleted_at IS NULL AND activo = TRUE",
            )
            .bind(d.producto_id)
            .fetch_optional(&mut *tx)
            .await?;
            let (precio, costo) =
                fila.ok_or_else(|| invalido("Uno de los productos no existe o está inactivo"))?;
            let precio = d.precio_venta.unwrap_or(precio);
            renglones.push((d, redondear(precio), costo));
        }

        let total = redondear(
            renglones
                .iter()
                .map(|(d, precio, _)| d.cantidad as f64 * precio)
                .sum(),
        );
        let (efectivo, qr) = montos_pago(datos, total)?;

        let venta_id = sqlx::query(
            "INSERT INTO ventas (usuario_id, sucursal_id, cliente_id, cliente, fecha, total, tipo_pago, monto_efectivo, monto_qr)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(usuario_id)
        .bind(sucursal_id)
        .bind(datos.cliente_id)
        .bind(datos.cliente.as_deref().unwrap_or("S/N"))
        .bind(fecha)
        .bind(total)
        .bind(&datos.tipo_pago)
        .bind(efectivo)
        .bind(qr)
        .execute(&mut *tx)
        .await?
        .last_insert_id();

        for (d, precio, costo) in renglones {
            let lotes: Vec<(u64, i64, f64)> = sqlx::query_as(
                "SELECT d.id, CAST(d.cantidad - d.cantidad_vendida AS SIGNED),
                        CAST(d.precio_compra AS DOUBLE)
                 FROM detalle_compras d
                 JOIN compras c ON c.id = d.compra_id AND c.estado = 'ACTIVO' AND c.sucursal_id = ?
                 WHERE d.producto_id = ? AND d.cantidad > d.cantidad_vendida
                 ORDER BY d.id = ? DESC, d.fecha_vencimiento IS NULL, d.fecha_vencimiento, d.id
                 FOR UPDATE",
            )
            .bind(sucursal_id) // solo el stock de la sucursal donde se vende
            .bind(d.producto_id)
            .bind(d.detalle_compra_id.unwrap_or(0)) // el lote elegido va primero
            .fetch_all(&mut *tx)
            .await?;

            let mut falta = d.cantidad as i64;
            for (lote_id, libre, precio_compra) in lotes {
                if falta == 0 {
                    break;
                }
                let toma = falta.min(libre);
                falta -= toma;

                sqlx::query(
                    "UPDATE detalle_compras SET cantidad_vendida = cantidad_vendida + ? WHERE id = ?",
                )
                .bind(toma)
                .bind(lote_id)
                .execute(&mut *tx)
                .await?;

                sqlx::query(
                    "INSERT INTO detalle_ventas
                        (venta_id, producto_id, detalle_compra_id, cantidad, precio_venta, precio_compra, subtotal)
                     VALUES (?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(venta_id)
                .bind(d.producto_id)
                .bind(lote_id)
                .bind(toma)
                .bind(precio)
                .bind(precio_compra)
                .bind(redondear(toma as f64 * precio))
                .execute(&mut *tx)
                .await?;
            }

            // Lo que no alcanzó de los lotes se vende igual, sin lote (no toca el stock)
            if falta > 0 {
                sqlx::query(
                    "INSERT INTO detalle_ventas
                        (venta_id, producto_id, detalle_compra_id, cantidad, precio_venta, precio_compra, subtotal)
                     VALUES (?, ?, NULL, ?, ?, ?, ?)",
                )
                .bind(venta_id)
                .bind(d.producto_id)
                .bind(falta)
                .bind(precio)
                .bind(costo)
                .bind(redondear(falta as f64 * precio))
                .execute(&mut *tx)
                .await?;
            }
        }

        tx.commit().await?;
        Ok((venta_id, total, efectivo, qr))
    }

    // Deja `nuevo` como precio de venta del producto. Devuelve el precio anterior
    // si cambió (None si el producto no existe o ya tenía ese precio).
    pub async fn actualizar_precio_producto(
        db: &MySqlPool,
        producto_id: u64,
        nuevo: f64,
    ) -> Result<Option<f64>, sqlx::Error> {
        let anterior: Option<(f64,)> = sqlx::query_as(
            "SELECT CAST(precio_venta AS DOUBLE) FROM productos WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(producto_id)
        .fetch_optional(db)
        .await?;
        let Some((anterior,)) = anterior else {
            return Ok(None);
        };
        if (anterior - nuevo).abs() < 0.005 {
            return Ok(None);
        }
        sqlx::query("UPDATE productos SET precio_venta = ? WHERE id = ?")
            .bind(nuevo)
            .bind(producto_id)
            .execute(db)
            .await?;
        Ok(Some(anterior))
    }

    // Registra un ingreso o egreso de caja. Devuelve (id, monto_efectivo, monto_qr).
    pub async fn crear_movimiento(
        db: &MySqlPool,
        usuario_id: u64,
        sucursal_id: u64,
        fecha: NaiveDate,
        m: &NuevoMovimiento,
    ) -> Result<(u64, f64, f64), AppError> {
        let total = redondear(m.monto);
        let (efectivo, qr) = reparto_pago(&m.tipo_pago, m.monto_efectivo, m.monto_qr, total)?;
        let persona = m
            .persona
            .as_deref()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .unwrap_or("S/N");
        let id = sqlx::query(
            "INSERT INTO ventas (tipo, usuario_id, sucursal_id, cliente, concepto, fecha, total, tipo_pago, monto_efectivo, monto_qr)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&m.tipo)
        .bind(usuario_id)
        .bind(sucursal_id)
        .bind(persona)
        .bind(m.concepto.trim())
        .bind(fecha)
        .bind(total)
        .bind(&m.tipo_pago)
        .bind(efectivo)
        .bind(qr)
        .execute(db)
        .await?
        .last_insert_id();
        Ok((id, efectivo, qr))
    }

    // Anular: la venta queda ANULADA y lo vendido vuelve a sus lotes
    pub async fn anular(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let mut tx = db.begin().await?;
        let r =
            sqlx::query("UPDATE ventas SET estado = 'ANULADO' WHERE id = ? AND estado = 'ACTIVO'")
                .bind(id)
                .execute(&mut *tx)
                .await?;
        if r.rows_affected() == 0 {
            return Ok(false);
        }
        // Se agrupa por lote: un mismo lote puede aparecer en varios renglones
        sqlx::query(
            "UPDATE detalle_compras dc
             JOIN (SELECT detalle_compra_id, SUM(cantidad) AS cant
                   FROM detalle_ventas WHERE venta_id = ? GROUP BY detalle_compra_id) x
               ON x.detalle_compra_id = dc.id
             SET dc.cantidad_vendida = dc.cantidad_vendida - x.cant",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(true)
    }
}

// Reparte el total entre efectivo y QR según el tipo de pago
fn montos_pago(datos: &NuevaVenta, total: f64) -> Result<(f64, f64), AppError> {
    reparto_pago(
        &datos.tipo_pago,
        datos.monto_efectivo,
        datos.monto_qr,
        total,
    )
}

fn reparto_pago(
    tipo_pago: &str,
    monto_efectivo: Option<f64>,
    monto_qr: Option<f64>,
    total: f64,
) -> Result<(f64, f64), AppError> {
    match tipo_pago {
        "EFECTIVO" => Ok((total, 0.0)),
        "QR" => Ok((0.0, total)),
        "MIXTO" => {
            let efectivo = redondear(monto_efectivo.unwrap_or(0.0));
            let qr = redondear(monto_qr.unwrap_or(0.0));
            if efectivo <= 0.0 || qr <= 0.0 {
                return Err(invalido(
                    "En pago mixto el monto en efectivo y el monto QR deben ser mayores a 0",
                ));
            }
            if (efectivo + qr - total).abs() > 0.005 {
                return Err(invalido(&format!(
                    "Efectivo + QR ({:.2}) debe ser igual al total ({total:.2})",
                    efectivo + qr
                )));
            }
            Ok((efectivo, qr))
        }
        _ => Err(invalido("Tipo de pago inválido (EFECTIVO, QR o MIXTO)")),
    }
}
