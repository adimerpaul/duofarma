use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Solo cuentan las ventas (tipo VENTA) activas: no las anuladas ni los ingresos/egresos

// Filtros del panel: sucursal y vendedor (None = todos). Son números, así que se
// escriben directo en el SQL sin riesgo de inyección.
#[derive(Clone, Copy, Default)]
pub struct Filtro {
    pub sucursal_id: Option<u64>,
    pub usuario_id: Option<u64>,
}

impl Filtro {
    // Condiciones extra sobre la tabla `ventas` (alias v)
    fn sql(&self) -> String {
        let mut s = String::from("v.tipo = 'VENTA' AND v.estado = 'ACTIVO'");
        if let Some(id) = self.sucursal_id {
            s.push_str(&format!(" AND v.sucursal_id = {id}"));
        }
        if let Some(id) = self.usuario_id {
            s.push_str(&format!(" AND v.usuario_id = {id}"));
        }
        s
    }
}

#[derive(Serialize)]
pub struct Resumen {
    pub total: f64,
    pub ventas: i64,
    pub unidades: i64,        // productos vendidos (unidades)
    pub ticket_promedio: f64, // total / ventas
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ganancia: Option<f64>,
}

// Un punto del gráfico: un día ("2026-11-29"), un mes ("2026-11-01") o una hora ("08")
#[derive(Serialize)]
pub struct Punto {
    pub clave: String,
    pub total: f64,
    pub ventas: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ganancia: Option<f64>,
    // Solo por hora: lo vendido a esa hora el día anterior (para comparar)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anterior: Option<f64>,
}

#[derive(Serialize, FromRow)]
pub struct Pagos {
    pub efectivo: f64,
    pub qr: f64,
    pub mixto: i64, // cuántas ventas se pagaron mixto
}

#[derive(Serialize, FromRow)]
pub struct ProductoTop {
    pub producto_id: u64,
    pub nombre: String,
    pub imagen: Option<String>,
    pub cantidad: i64,
    pub total: f64,
    pub ganancia: f64,
}

#[derive(Serialize, FromRow)]
pub struct VentasUsuario {
    pub usuario_id: u64,
    pub nombre: String,
    pub ventas: i64,
    pub total: f64,
}

#[derive(Serialize, FromRow)]
pub struct Opcion {
    pub id: u64,
    pub nombre: String,
}

pub async fn resumen(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
    con_ganancia: bool,
) -> Result<Resumen, sqlx::Error> {
    let (ventas, total): (i64, f64) = sqlx::query_as(&format!(
        "SELECT COUNT(*), CAST(COALESCE(SUM(v.total), 0) AS DOUBLE)
         FROM ventas v WHERE {} AND v.fecha BETWEEN ? AND ?",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_one(db)
    .await?;

    let (unidades, ganancia): (i64, f64) = sqlx::query_as(&format!(
        "SELECT CAST(COALESCE(SUM(d.cantidad), 0) AS SIGNED),
                CAST(COALESCE(SUM(d.subtotal - d.cantidad * d.precio_compra), 0) AS DOUBLE)
         FROM detalle_ventas d
         JOIN ventas v ON v.id = d.venta_id
         WHERE {} AND v.fecha BETWEEN ? AND ?",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_one(db)
    .await?;

    Ok(Resumen {
        total: redondear(total),
        ventas,
        unidades,
        ticket_promedio: if ventas > 0 {
            redondear(total / ventas as f64)
        } else {
            0.0
        },
        ganancia: con_ganancia.then(|| redondear(ganancia)),
    })
}

// Un punto por día (los días sin ventas van en 0)
pub async fn por_dia(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
    con_ganancia: bool,
) -> Result<Vec<Punto>, sqlx::Error> {
    let filas: Vec<(NaiveDate, f64, i64)> = sqlx::query_as(&format!(
        "SELECT v.fecha, CAST(SUM(v.total) AS DOUBLE), COUNT(*)
         FROM ventas v WHERE {} AND v.fecha BETWEEN ? AND ?
         GROUP BY v.fecha",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await?;

    let ganancias: Vec<(NaiveDate, f64)> = if con_ganancia {
        sqlx::query_as(&format!(
            "SELECT v.fecha, CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE {} AND v.fecha BETWEEN ? AND ?
             GROUP BY v.fecha",
            f.sql()
        ))
        .bind(desde)
        .bind(hasta)
        .fetch_all(db)
        .await?
    } else {
        Vec::new()
    };

    let mut puntos = Vec::new();
    let mut fecha = desde;
    while fecha <= hasta {
        let fila = filas.iter().find(|x| x.0 == fecha);
        puntos.push(Punto {
            clave: fecha.to_string(),
            total: redondear(fila.map_or(0.0, |x| x.1)),
            ventas: fila.map_or(0, |x| x.2),
            ganancia: con_ganancia
                .then(|| redondear(ganancias.iter().find(|g| g.0 == fecha).map_or(0.0, |g| g.1))),
            anterior: None,
        });
        match fecha.succ_opt() {
            Some(siguiente) => fecha = siguiente,
            None => break,
        }
    }
    Ok(puntos)
}

// Un punto por mes (rangos largos, como el año). clave = día 1 del mes.
pub async fn por_mes(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
    con_ganancia: bool,
) -> Result<Vec<Punto>, sqlx::Error> {
    let filas: Vec<(i64, i64, f64, i64)> = sqlx::query_as(&format!(
        "SELECT CAST(YEAR(v.fecha) AS SIGNED), CAST(MONTH(v.fecha) AS SIGNED),
                CAST(SUM(v.total) AS DOUBLE), COUNT(*)
         FROM ventas v WHERE {} AND v.fecha BETWEEN ? AND ?
         GROUP BY 1, 2",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await?;

    let ganancias: Vec<(i64, i64, f64)> = if con_ganancia {
        sqlx::query_as(&format!(
            "SELECT CAST(YEAR(v.fecha) AS SIGNED), CAST(MONTH(v.fecha) AS SIGNED),
                    CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE {} AND v.fecha BETWEEN ? AND ?
             GROUP BY 1, 2",
            f.sql()
        ))
        .bind(desde)
        .bind(hasta)
        .fetch_all(db)
        .await?
    } else {
        Vec::new()
    };

    let mut puntos = Vec::new();
    let mut mes = desde.with_day(1).unwrap_or(desde);
    while mes <= hasta {
        let (a, m) = (mes.year() as i64, mes.month() as i64);
        let fila = filas.iter().find(|x| x.0 == a && x.1 == m);
        puntos.push(Punto {
            clave: mes.to_string(),
            total: redondear(fila.map_or(0.0, |x| x.2)),
            ventas: fila.map_or(0, |x| x.3),
            ganancia: con_ganancia.then(|| {
                redondear(
                    ganancias
                        .iter()
                        .find(|g| g.0 == a && g.1 == m)
                        .map_or(0.0, |g| g.2),
                )
            }),
            anterior: None,
        });
        match mes.checked_add_months(Months::new(1)) {
            Some(siguiente) => mes = siguiente,
            None => break,
        }
    }
    Ok(puntos)
}

// Un punto por hora de un día, con lo del día anterior a la misma hora para comparar.
// Se muestran de 7:00 a 21:00, ampliando si hubo ventas antes o después.
pub async fn por_hora(
    db: &MySqlPool,
    dia: NaiveDate,
    f: Filtro,
    con_ganancia: bool,
) -> Result<Vec<Punto>, sqlx::Error> {
    let sql_totales = format!(
        "SELECT CAST(HOUR(v.created_at) AS SIGNED), CAST(SUM(v.total) AS DOUBLE), COUNT(*)
         FROM ventas v WHERE {} AND v.fecha = ?
         GROUP BY 1",
        f.sql()
    );
    let totales = |fecha: NaiveDate| {
        sqlx::query_as::<_, (i64, f64, i64)>(&sql_totales)
            .bind(fecha)
            .fetch_all(db)
    };
    let filas = totales(dia).await?;
    let anteriores = match dia.pred_opt() {
        Some(ayer) => totales(ayer).await?,
        None => Vec::new(),
    };

    let ganancias: Vec<(i64, f64)> = if con_ganancia {
        sqlx::query_as(&format!(
            "SELECT CAST(HOUR(v.created_at) AS SIGNED),
                    CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE)
             FROM detalle_ventas d
             JOIN ventas v ON v.id = d.venta_id
             WHERE {} AND v.fecha = ?
             GROUP BY 1",
            f.sql()
        ))
        .bind(dia)
        .fetch_all(db)
        .await?
    } else {
        Vec::new()
    };

    let horas = filas.iter().chain(anteriores.iter()).map(|x| x.0);
    let primera = horas.clone().min().unwrap_or(7).min(7);
    let ultima = horas.max().unwrap_or(21).max(21);

    Ok((primera..=ultima)
        .map(|h| {
            let fila = filas.iter().find(|x| x.0 == h);
            Punto {
                clave: format!("{h:02}"),
                total: redondear(fila.map_or(0.0, |x| x.1)),
                ventas: fila.map_or(0, |x| x.2),
                ganancia: con_ganancia
                    .then(|| redondear(ganancias.iter().find(|g| g.0 == h).map_or(0.0, |g| g.1))),
                anterior: Some(redondear(
                    anteriores.iter().find(|x| x.0 == h).map_or(0.0, |x| x.1),
                )),
            }
        })
        .collect())
}

pub async fn pagos(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
) -> Result<Pagos, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT CAST(COALESCE(SUM(v.monto_efectivo), 0) AS DOUBLE) AS efectivo,
                CAST(COALESCE(SUM(v.monto_qr), 0) AS DOUBLE) AS qr,
                CAST(COALESCE(SUM(v.tipo_pago = 'MIXTO'), 0) AS SIGNED) AS mixto
         FROM ventas v WHERE {} AND v.fecha BETWEEN ? AND ?",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_one(db)
    .await
}

pub async fn productos_top(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
) -> Result<Vec<ProductoTop>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT p.id AS producto_id, p.nombre, p.imagen,
                CAST(SUM(d.cantidad) AS SIGNED) AS cantidad,
                CAST(SUM(d.subtotal) AS DOUBLE) AS total,
                CAST(SUM(d.subtotal - d.cantidad * d.precio_compra) AS DOUBLE) AS ganancia
         FROM detalle_ventas d
         JOIN ventas v    ON v.id = d.venta_id
         JOIN productos p ON p.id = d.producto_id
         WHERE {} AND v.fecha BETWEEN ? AND ?
         GROUP BY p.id, p.nombre, p.imagen
         ORDER BY cantidad DESC
         LIMIT 10",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await
}

pub async fn por_usuario(
    db: &MySqlPool,
    desde: NaiveDate,
    hasta: NaiveDate,
    f: Filtro,
) -> Result<Vec<VentasUsuario>, sqlx::Error> {
    sqlx::query_as(&format!(
        "SELECT v.usuario_id, COALESCE(u.nombre, 'Sin usuario') AS nombre,
                COUNT(*) AS ventas,
                CAST(SUM(v.total) AS DOUBLE) AS total
         FROM ventas v
         LEFT JOIN usuarios u ON u.id = v.usuario_id
         WHERE {} AND v.fecha BETWEEN ? AND ?
         GROUP BY v.usuario_id, u.nombre
         ORDER BY total DESC",
        f.sql()
    ))
    .bind(desde)
    .bind(hasta)
    .fetch_all(db)
    .await
}

// Vendedores para el filtro: usuarios activos (de la sucursal, si se eligió una)
pub async fn vendedores(
    db: &MySqlPool,
    sucursal_id: Option<u64>,
) -> Result<Vec<Opcion>, sqlx::Error> {
    let filtro = sucursal_id
        .map(|id| format!(" AND (u.sucursal_id = {id} OR EXISTS (SELECT 1 FROM ventas v WHERE v.usuario_id = u.id AND v.sucursal_id = {id}))"))
        .unwrap_or_default();
    sqlx::query_as(&format!(
        "SELECT u.id, u.nombre FROM usuarios u
         WHERE u.deleted_at IS NULL{filtro}
         ORDER BY u.nombre"
    ))
    .fetch_all(db)
    .await
}

fn redondear(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
