use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Solo cuentan las ventas (tipo VENTA) activas: no las anuladas ni los ingresos/egresos

#[derive(Serialize)]
pub struct Resumen {
    pub total: f64,
    pub ventas: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ganancia: Option<f64>,
}

#[derive(Serialize)]
pub struct Dia {
    pub fecha: NaiveDate,
    pub total: f64,
    pub ventas: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ganancia: Option<f64>,
}

#[derive(Serialize, FromRow)]
pub struct Pagos {
    pub efectivo: f64,
    pub qr: f64,
}

#[derive(Serialize, FromRow)]
pub struct ProductoTop {
    pub producto_id: u64,
    pub nombre: String,
    pub imagen: Option<String>,
    pub cantidad: i64,
    pub total: f64,
}

#[derive(Serialize, FromRow)]
pub struct VentasUsuario {
    pub nombre: String,
    pub ventas: i64,
    pub total: f64,
}

pub async fn resumen(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    con_ganancia: bool,
) -> Result<Resumen, sqlx::Error> {
    let (ventas, total): (i64, f64) = sqlx::query_as(
        "SELECT COUNT(*), CAST(COALESCE(SUM(total), 0) AS DOUBLE)
         FROM ventas WHERE tipo = 'VENTA' AND estado = 'ACTIVO' AND fecha BETWEEN ? AND ?",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_one(db)
    .await?;

    let ganancia = if con_ganancia {
        let (g,): (f64,) = sqlx::query_as(
            "SELECT CAST(COALESCE(SUM(d.subtotal - d.cantidad * d.precio_compra), 0) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE v.tipo = 'VENTA' AND v.estado = 'ACTIVO' AND v.fecha BETWEEN ? AND ?",
        )
        .bind(desde)
        .bind(hasta)
        .fetch_one(db)
        .await?;
        Some(redondear(g))
    } else {
        None
    };
    Ok(Resumen {
        total: redondear(total),
        ventas,
        ganancia,
    })
}

// Un registro por día (los días sin ventas van en 0)
pub async fn por_dia(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    con_ganancia: bool,
) -> Result<Vec<Dia>, sqlx::Error> {
    let filas: Vec<(NaiveDate, f64, i64)> = sqlx::query_as(
        "SELECT fecha, CAST(SUM(total) AS DOUBLE), COUNT(*)
         FROM ventas WHERE tipo = 'VENTA' AND estado = 'ACTIVO' AND fecha BETWEEN ? AND ?
         GROUP BY fecha",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await?;

    let ganancias: Vec<(NaiveDate, f64)> = if con_ganancia {
        sqlx::query_as(
            "SELECT v.fecha, CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE v.tipo = 'VENTA' AND v.estado = 'ACTIVO' AND v.fecha BETWEEN ? AND ?
             GROUP BY v.fecha",
        )
        .bind(desde)
        .bind(hasta)
        .fetch_all(db)
        .await?
    } else {
        Vec::new()
    };

    let mut dias = Vec::new();
    let mut fecha = desde;
    while fecha <= hasta {
        let fila = filas.iter().find(|f| f.0 == fecha);
        dias.push(Dia {
            fecha,
            total: redondear(fila.map_or(0.0, |f| f.1)),
            ventas: fila.map_or(0, |f| f.2),
            ganancia: con_ganancia
                .then(|| redondear(ganancias.iter().find(|g| g.0 == fecha).map_or(0.0, |g| g.1))),
        });
        match fecha.succ_opt() {
            Some(siguiente) => fecha = siguiente,
            None => break,
        }
    }
    Ok(dias)
}

// Un registro por mes (para rangos largos, como el año). `fecha` = día 1 del mes.
pub async fn por_mes(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    con_ganancia: bool,
) -> Result<Vec<Dia>, sqlx::Error> {
    let filas: Vec<(i32, i32, f64, i64)> = sqlx::query_as(
        "SELECT YEAR(fecha), MONTH(fecha), CAST(SUM(total) AS DOUBLE), COUNT(*)
         FROM ventas WHERE tipo = 'VENTA' AND estado = 'ACTIVO' AND fecha BETWEEN ? AND ?
         GROUP BY YEAR(fecha), MONTH(fecha)",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await?;

    let ganancias: Vec<(i32, i32, f64)> = if con_ganancia {
        sqlx::query_as(
            "SELECT YEAR(v.fecha), MONTH(v.fecha),
                    CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE v.tipo = 'VENTA' AND v.estado = 'ACTIVO' AND v.fecha BETWEEN ? AND ?
             GROUP BY YEAR(v.fecha), MONTH(v.fecha)",
        )
        .bind(desde)
        .bind(hasta)
        .fetch_all(db)
        .await?
    } else {
        Vec::new()
    };

    let mut meses = Vec::new();
    let Some(mut mes) = desde.with_day(1) else {
        return Ok(meses);
    };
    while mes <= hasta {
        let (a, m) = (mes.year(), mes.month() as i32);
        let fila = filas.iter().find(|f| f.0 == a && f.1 == m);
        meses.push(Dia {
            fecha: mes,
            total: redondear(fila.map_or(0.0, |f| f.2)),
            ventas: fila.map_or(0, |f| f.3),
            ganancia: con_ganancia.then(|| {
                redondear(
                    ganancias
                        .iter()
                        .find(|g| g.0 == a && g.1 == m)
                        .map_or(0.0, |g| g.2),
                )
            }),
        });
        match mes.checked_add_months(Months::new(1)) {
            Some(siguiente) => mes = siguiente,
            None => break,
        }
    }
    Ok(meses)
}

pub async fn pagos(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
) -> Result<Pagos, sqlx::Error> {
    sqlx::query_as(
        "SELECT CAST(COALESCE(SUM(monto_efectivo), 0) AS DOUBLE) AS efectivo,
                CAST(COALESCE(SUM(monto_qr), 0) AS DOUBLE) AS qr
         FROM ventas WHERE tipo = 'VENTA' AND estado = 'ACTIVO' AND fecha BETWEEN ? AND ?",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_one(db)
    .await
}

pub async fn productos_top(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
) -> Result<Vec<ProductoTop>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.id AS producto_id, p.nombre, p.imagen,
                CAST(SUM(d.cantidad) AS SIGNED) AS cantidad,
                CAST(SUM(d.subtotal) AS DOUBLE) AS total
         FROM detalle_ventas d
         JOIN ventas v    ON v.id = d.venta_id
         JOIN productos p ON p.id = d.producto_id
         WHERE v.tipo = 'VENTA' AND v.estado = 'ACTIVO' AND v.fecha BETWEEN ? AND ?
         GROUP BY p.id, p.nombre, p.imagen
         ORDER BY cantidad DESC
         LIMIT 10",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await
}

pub async fn por_usuario(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
) -> Result<Vec<VentasUsuario>, sqlx::Error> {
    sqlx::query_as(
        "SELECT COALESCE(u.nombre, 'Sin usuario') AS nombre,
                COUNT(*) AS ventas,
                CAST(SUM(v.total) AS DOUBLE) AS total
         FROM ventas v
         LEFT JOIN usuarios u ON u.id = v.usuario_id
         WHERE v.tipo = 'VENTA' AND v.estado = 'ACTIVO' AND v.fecha BETWEEN ? AND ?
         GROUP BY v.usuario_id, u.nombre
         ORDER BY total DESC",
    )
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await
}

fn redondear(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
