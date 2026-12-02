use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

// Cabecera de una compra (con el nombre de quien la registró)
#[derive(Serialize, FromRow)]
pub struct Compra {
    pub id: u64,
    pub usuario_id: u64,
    pub usuario: Option<String>,
    pub sucursal_id: u64, // sucursal a la que entra la mercadería
    pub sucursal: Option<String>,
    pub proveedor_id: Option<u64>,
    pub proveedor: Option<String>,
    pub proveedor_nit: Option<String>,
    pub nro_factura: Option<String>,
    pub fecha: NaiveDate,
    pub total: f64,
    pub observacion: Option<String>,
    pub estado: String,
    pub items: i64,
    pub created_at: NaiveDateTime,
}

// Un renglón (lote) de la compra
#[derive(Serialize, FromRow)]
pub struct DetalleCompra {
    pub id: u64,
    pub compra_id: u64,
    pub producto_id: u64,
    pub producto: String,
    pub unidad: String,
    pub imagen: Option<String>,
    pub cantidad: i32,
    pub cantidad_vendida: i32,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub subtotal: f64,
    pub lote: Option<String>,
    pub fecha_vencimiento: Option<NaiveDate>,
}

#[derive(Deserialize, Serialize)]
pub struct NuevoDetalle {
    pub producto_id: u64,
    pub cantidad: i32,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub lote: Option<String>,
    pub fecha_vencimiento: Option<NaiveDate>,
}

#[derive(Deserialize, Serialize)]
pub struct NuevaCompra {
    // Sucursal a la que entra el stock (por defecto la del usuario)
    pub sucursal_id: Option<u64>,
    pub proveedor_id: Option<u64>,
    pub nro_factura: Option<String>,
    pub fecha: NaiveDate,
    pub observacion: Option<String>,
    pub detalles: Vec<NuevoDetalle>,
}

const SELECT: &str = "
    SELECT c.id, c.usuario_id, u.nombre AS usuario, c.sucursal_id, s.nombre AS sucursal, c.proveedor_id, pr.nombre AS proveedor, pr.nit AS proveedor_nit, c.nro_factura, c.fecha,
           CAST(c.total AS DOUBLE) AS total, c.observacion, c.estado,
           (SELECT COUNT(*) FROM detalle_compras d WHERE d.compra_id = c.id) AS items,
           c.created_at
    FROM compras c
    LEFT JOIN usuarios u ON u.id = c.usuario_id
    LEFT JOIN sucursales s ON s.id = c.sucursal_id
    LEFT JOIN proveedores pr ON pr.id = c.proveedor_id";

const SELECT_DETALLE: &str = "
    SELECT d.id, d.compra_id, d.producto_id, p.nombre AS producto, p.unidad, p.imagen,
           d.cantidad, d.cantidad_vendida,
           CAST(d.precio_compra AS DOUBLE) AS precio_compra,
           CAST(d.precio_venta AS DOUBLE)  AS precio_venta,
           CAST(d.subtotal AS DOUBLE)      AS subtotal,
           d.lote, d.fecha_vencimiento
    FROM detalle_compras d
    JOIN productos p ON p.id = d.producto_id";

fn redondear(valor: f64) -> f64 {
    (valor * 100.0).round() / 100.0
}

impl Compra {
    // Compras de una sucursal entre dos fechas, la más reciente primero
    pub async fn entre_fechas(
        db: &MySqlPool,
        desde: NaiveDate,
        hasta: NaiveDate,
        sucursal_id: u64,
    ) -> Result<Vec<Compra>, sqlx::Error> {
        sqlx::query_as(&format!(
            "{SELECT} WHERE c.fecha BETWEEN ? AND ? AND c.sucursal_id = ?
             ORDER BY c.fecha DESC, c.id DESC"
        ))
        .bind(desde)
        .bind(hasta)
        .bind(sucursal_id)
        .fetch_all(db)
        .await
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Compra>, sqlx::Error> {
        sqlx::query_as(&format!("{SELECT} WHERE c.id = ?"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    pub async fn detalles(
        db: &MySqlPool,
        compra_id: u64,
    ) -> Result<Vec<DetalleCompra>, sqlx::Error> {
        sqlx::query_as(&format!(
            "{SELECT_DETALLE} WHERE d.compra_id = ? ORDER BY d.id"
        ))
        .bind(compra_id)
        .fetch_all(db)
        .await
    }

    // Lotes de un producto en una sucursal (para ver de qué compras viene su stock)
    pub async fn lotes_de_producto(
        db: &MySqlPool,
        producto_id: u64,
        sucursal_id: u64,
    ) -> Result<Vec<DetalleCompra>, sqlx::Error> {
        sqlx::query_as(&format!(
            "{SELECT_DETALLE}
             JOIN compras c ON c.id = d.compra_id AND c.estado = 'ACTIVO' AND c.sucursal_id = ?
             WHERE d.producto_id = ?
             ORDER BY d.fecha_vencimiento IS NULL, d.fecha_vencimiento, d.id"
        ))
        .bind(sucursal_id)
        .bind(producto_id)
        .fetch_all(db)
        .await
    }

    // Lotes de la sucursal que todavía tienen stock (para elegir de cuál vender),
    // el que vence primero arriba
    pub async fn lotes_con_stock(
        db: &MySqlPool,
        producto_id: u64,
        sucursal_id: u64,
    ) -> Result<Vec<DetalleCompra>, sqlx::Error> {
        sqlx::query_as(&format!(
            "{SELECT_DETALLE}
             JOIN compras c ON c.id = d.compra_id AND c.estado = 'ACTIVO' AND c.sucursal_id = ?
             WHERE d.producto_id = ? AND d.cantidad > d.cantidad_vendida
             ORDER BY d.fecha_vencimiento IS NULL, d.fecha_vencimiento, d.id"
        ))
        .bind(sucursal_id)
        .bind(producto_id)
        .fetch_all(db)
        .await
    }

    // Guarda cabecera + detalle en una sola transacción. Cada renglón es un lote
    // nuevo (stock) y los precios del producto se actualizan con los de esta compra.
    pub async fn crear(
        db: &MySqlPool,
        usuario_id: u64,
        sucursal_id: u64,
        datos: &NuevaCompra,
    ) -> Result<(u64, f64), sqlx::Error> {
        let total = redondear(
            datos
                .detalles
                .iter()
                .map(|d| d.cantidad as f64 * d.precio_compra)
                .sum(),
        );

        let mut tx = db.begin().await?;
        let compra_id = sqlx::query(
            "INSERT INTO compras (usuario_id, sucursal_id, proveedor_id, nro_factura, fecha, total, observacion)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(usuario_id)
        .bind(sucursal_id)
        .bind(datos.proveedor_id)
        .bind(&datos.nro_factura)
        .bind(datos.fecha)
        .bind(total)
        .bind(&datos.observacion)
        .execute(&mut *tx)
        .await?
        .last_insert_id();

        for d in &datos.detalles {
            sqlx::query(
                "INSERT INTO detalle_compras
                    (compra_id, producto_id, cantidad, precio_compra, precio_venta, subtotal, lote, fecha_vencimiento)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(compra_id)
            .bind(d.producto_id)
            .bind(d.cantidad)
            .bind(d.precio_compra)
            .bind(d.precio_venta)
            .bind(redondear(d.cantidad as f64 * d.precio_compra))
            .bind(&d.lote)
            .bind(d.fecha_vencimiento)
            .execute(&mut *tx)
            .await?;

            sqlx::query("UPDATE productos SET precio_compra = ?, precio_venta = ? WHERE id = ?")
                .bind(d.precio_compra)
                .bind(d.precio_venta)
                .bind(d.producto_id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok((compra_id, total))
    }

    // ¿Algún lote de esta compra ya tuvo ventas?
    pub async fn tiene_ventas(db: &MySqlPool, compra_id: u64) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM detalle_compras WHERE compra_id = ? AND cantidad_vendida > 0",
        )
        .bind(compra_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    // Anular: el stock de sus lotes deja de contarse
    pub async fn anular(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r =
            sqlx::query("UPDATE compras SET estado = 'ANULADO' WHERE id = ? AND estado = 'ACTIVO'")
                .bind(id)
                .execute(db)
                .await?;
        Ok(r.rows_affected() > 0)
    }
}

// ¿Existen (y no están eliminados) todos estos productos?
pub async fn productos_existen(db: &MySqlPool, ids: &[u64]) -> Result<bool, sqlx::Error> {
    let mut unicos = ids.to_vec();
    unicos.sort_unstable();
    unicos.dedup();
    let marcas = vec!["?"; unicos.len()].join(",");
    let sql =
        format!("SELECT COUNT(*) FROM productos WHERE deleted_at IS NULL AND id IN ({marcas})");
    let mut q = sqlx::query_as::<_, (i64,)>(&sql);
    for id in &unicos {
        q = q.bind(id);
    }
    let (n,) = q.fetch_one(db).await?;
    Ok(n as usize == unicos.len())
}

// Lote con stock y fecha de vencimiento (para "por vencer" y "vencidos")
#[derive(Serialize, FromRow)]
pub struct LoteVencimiento {
    pub detalle_id: u64,
    pub compra_id: u64,
    pub fecha_compra: NaiveDate,
    pub proveedor: Option<String>,
    pub producto_id: u64,
    pub producto: String,
    pub unidad: String,
    pub imagen: Option<String>,
    pub lote: Option<String>,
    pub fecha_vencimiento: NaiveDate,
    pub dias: i64, // días que faltan (negativo = ya venció)
    pub stock: i64,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub valor: f64, // stock * precio_compra (plata en riesgo)
}

impl LoteVencimiento {
    // Lotes de una sucursal.
    // vencidos = true -> ya vencidos; false -> vencen dentro de `dias` días
    pub async fn listar(
        db: &MySqlPool,
        sucursal_id: u64,
        vencidos: bool,
        dias: i64,
    ) -> Result<Vec<LoteVencimiento>, sqlx::Error> {
        let rango = if vencidos {
            "d.fecha_vencimiento < CURDATE()"
        } else {
            "d.fecha_vencimiento BETWEEN CURDATE() AND DATE_ADD(CURDATE(), INTERVAL ? DAY)"
        };
        let sql = format!(
            "SELECT d.id AS detalle_id, d.compra_id, c.fecha AS fecha_compra, pr.nombre AS proveedor,
                    d.producto_id, p.nombre AS producto, p.unidad, p.imagen, d.lote, d.fecha_vencimiento,
                    CAST(DATEDIFF(d.fecha_vencimiento, CURDATE()) AS SIGNED) AS dias,
                    CAST(d.cantidad - d.cantidad_vendida AS SIGNED) AS stock,
                    CAST(d.precio_compra AS DOUBLE) AS precio_compra,
                    CAST(d.precio_venta AS DOUBLE) AS precio_venta,
                    CAST((d.cantidad - d.cantidad_vendida) * d.precio_compra AS DOUBLE) AS valor
             FROM detalle_compras d
             JOIN compras c ON c.id = d.compra_id AND c.estado = 'ACTIVO' AND c.sucursal_id = ?
             JOIN productos p ON p.id = d.producto_id AND p.deleted_at IS NULL
             LEFT JOIN proveedores pr ON pr.id = c.proveedor_id
             WHERE d.fecha_vencimiento IS NOT NULL
               AND d.cantidad - d.cantidad_vendida > 0
               AND {rango}
             ORDER BY d.fecha_vencimiento, p.nombre"
        );
        let mut q = sqlx::query_as::<_, LoteVencimiento>(&sql).bind(sucursal_id);
        if !vencidos {
            q = q.bind(dias);
        }
        q.fetch_all(db).await
    }
}
