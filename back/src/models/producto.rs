use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

pub const UNIDADES: [&str; 14] = [
    "UNIDAD",
    "CAJAS",
    "FRASCOS",
    "COMPRIMIDOS",
    "TUBOS",
    "CAPSULAS",
    "AMPOLLAS",
    "TABLETAS",
    "SOBRES",
    "PAQUETES",
    "BLISTER",
    "SUSPENSION",
    "JARABE",
    "OTRO",
];

// Columnas de productos + stock calculado de los lotes (compras activas).
// Lo vendido sin stock no lo descuenta: el stock solo sale de las compras.
// Con sucursal: solo el stock de esa sucursal (sus compras); sin ella, el de todas.
// Los DECIMAL se leen como DOUBLE para no depender de otra librería.
// (El id de sucursal es un número: se puede poner en el SQL sin riesgo.)
pub fn select_productos(sucursal_id: Option<u64>) -> String {
    let por_sucursal = sucursal_id
        .map(|id| format!(" AND c.sucursal_id = {id}"))
        .unwrap_or_default();
    format!(
        "
    SELECT p.id, p.codigo, p.nombre, p.nombre_comun, p.composicion, p.marca, p.distribuidora,
           p.unidad, p.registro_sanitario, p.pais_origen, p.descripcion, p.imagen,
           CAST(p.precio_compra AS DOUBLE) AS precio_compra,
           CAST(p.precio_venta AS DOUBLE)  AS precio_venta,
           p.activo, p.created_at, p.updated_at, p.deleted_at,
           CAST(COALESCE(s.comprada, 0) AS SIGNED) AS cantidad_comprada,
           CAST(COALESCE(s.vendida, 0)  AS SIGNED) AS cantidad_vendida,
           CAST(COALESCE(s.comprada, 0) - COALESCE(s.vendida, 0) AS SIGNED) AS stock
    FROM productos p
    LEFT JOIN (
        SELECT d.producto_id, SUM(d.cantidad) AS comprada, SUM(d.cantidad_vendida) AS vendida
        FROM detalle_compras d
        JOIN compras c ON c.id = d.compra_id AND c.estado = 'ACTIVO'{por_sucursal}
        GROUP BY d.producto_id
    ) s ON s.producto_id = p.id"
    )
}

// Modelo Producto (sin columna cantidad: el stock sale de detalle_compras)
#[derive(Serialize, FromRow)]
pub struct Producto {
    pub id: u64,
    pub codigo: Option<String>,
    pub nombre: String,
    pub nombre_comun: Option<String>,
    pub composicion: Option<String>,
    pub marca: Option<String>,
    pub distribuidora: Option<String>,
    pub unidad: String,
    pub registro_sanitario: Option<String>,
    pub pais_origen: Option<String>,
    pub descripcion: Option<String>,
    pub imagen: Option<String>,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub activo: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
    pub cantidad_comprada: i64,
    pub cantidad_vendida: i64,
    pub stock: i64,
}

// Datos editables (crear / actualizar)
#[derive(Deserialize, Serialize, Clone)]
pub struct DatosProducto {
    pub codigo: Option<String>,
    pub nombre: String,
    pub nombre_comun: Option<String>,
    pub composicion: Option<String>,
    pub marca: Option<String>,
    pub distribuidora: Option<String>,
    pub unidad: String,
    pub registro_sanitario: Option<String>,
    pub pais_origen: Option<String>,
    pub descripcion: Option<String>,
    pub precio_compra: f64,
    pub precio_venta: f64,
    pub activo: bool,
}

// Expresión SQL del stock (la misma que usa SELECT)
const EXPR_STOCK: &str = "(COALESCE(s.comprada, 0) - COALESCE(s.vendida, 0))";

// Columnas de texto que se pueden filtrar con "contiene" (como el autofiltro de Excel)
pub const COLUMNAS_TEXTO: [(&str, &str); 6] = [
    ("codigo", "p.codigo"),
    ("nombre", "p.nombre"),
    ("nombre_comun", "p.nombre_comun"),
    ("marca", "p.marca"),
    ("distribuidora", "p.distribuidora"),
    ("composicion", "p.composicion"),
];

// Columnas numéricas que se pueden filtrar por mínimo / máximo
pub const COLUMNAS_NUMERO: [(&str, &str); 4] = [
    ("precio_compra", "p.precio_compra"),
    ("precio_venta", "p.precio_venta"),
    ("ganancia", "(p.precio_venta - p.precio_compra)"),
    ("stock", EXPR_STOCK),
];

// Columnas por las que se puede ordenar (nunca se arma SQL con texto del usuario)
fn columna_orden(nombre: &str) -> Option<&'static str> {
    match nombre {
        "unidad" => Some("p.unidad"),
        _ => COLUMNAS_TEXTO
            .iter()
            .chain(COLUMNAS_NUMERO.iter())
            .find(|(n, _)| *n == nombre)
            .map(|(_, sql)| *sql),
    }
}

// Filtros del listado
#[derive(Default)]
pub struct Filtro<'a> {
    pub buscar: &'a str,
    pub eliminados: bool,
    pub solo_activos: bool,
    pub con_stock: bool,
    pub pagina: u64,
    pub por_pagina: u64,
    // Filtros por columna
    pub textos: Vec<(&'static str, String)>, // (expresión SQL, texto buscado)
    pub unidades: Vec<String>,
    pub rangos: Vec<(&'static str, Option<f64>, Option<f64>)>, // (expresión, mínimo, máximo)
    pub orden: Option<&'a str>,
    pub descendente: bool,
    // true -> "buscar" no mira el nombre genérico (solo nombre, marca y código)
    pub sin_generico: bool,
    // Stock de esta sucursal (None = de todas)
    pub sucursal_id: Option<u64>,
}

// Valor que se enlaza a la consulta (en el mismo orden que los "?")
enum Valor {
    Texto(String),
    Numero(f64),
}

impl Producto {
    // Listado paginado con búsqueda general, filtros por columna y orden
    pub async fn paginar(
        db: &MySqlPool,
        f: &Filtro<'_>,
    ) -> Result<(Vec<Producto>, i64), sqlx::Error> {
        let mut condiciones: Vec<String> = vec![
            if f.eliminados {
                "p.deleted_at IS NOT NULL"
            } else {
                "p.deleted_at IS NULL"
            }
            .to_string(),
        ];
        let mut valores: Vec<Valor> = Vec::new();

        if f.solo_activos {
            condiciones.push("p.activo = TRUE".into());
        }
        if f.con_stock {
            condiciones.push(format!("{EXPR_STOCK} > 0"));
        }
        let buscar = f.buscar.trim();
        let patron = format!("%{buscar}%");
        if !buscar.is_empty() {
            // sin_generico: solo nombre, marca y código (el genérico importado
            // tiene muchos datos incorrectos y trae resultados que no son)
            if f.sin_generico {
                condiciones.push("(p.nombre LIKE ? OR p.marca LIKE ? OR p.codigo = ?)".into());
            } else {
                condiciones.push(
                    "(p.nombre LIKE ? OR p.nombre_comun LIKE ? OR p.marca LIKE ? OR p.codigo = ?)"
                        .into(),
                );
                valores.push(Valor::Texto(patron.clone()));
            }
            valores.push(Valor::Texto(patron.clone()));
            valores.push(Valor::Texto(patron.clone()));
            valores.push(Valor::Texto(buscar.to_string())); // código exacto
        }
        for (columna, texto) in &f.textos {
            condiciones.push(format!("{columna} LIKE ?"));
            valores.push(Valor::Texto(format!("%{}%", texto.trim())));
        }
        if !f.unidades.is_empty() {
            let marcas = vec!["?"; f.unidades.len()].join(", ");
            condiciones.push(format!("p.unidad IN ({marcas})"));
            valores.extend(f.unidades.iter().cloned().map(Valor::Texto));
        }
        for (columna, minimo, maximo) in &f.rangos {
            if let Some(minimo) = minimo {
                condiciones.push(format!("{columna} >= ?"));
                valores.push(Valor::Numero(*minimo));
            }
            if let Some(maximo) = maximo {
                condiciones.push(format!("{columna} <= ?"));
                valores.push(Valor::Numero(*maximo));
            }
        }
        let filtro = format!(" WHERE {}", condiciones.join(" AND "));

        let select = select_productos(f.sucursal_id);
        let sql_total = format!("SELECT COUNT(*) FROM ({select}{filtro}) t");
        let mut q_total = sqlx::query_as::<_, (i64,)>(&sql_total);
        for v in &valores {
            q_total = match v {
                Valor::Texto(t) => q_total.bind(t),
                Valor::Numero(n) => q_total.bind(n),
            };
        }
        let (total,) = q_total.fetch_one(db).await?;

        let direccion = if f.descendente { "DESC" } else { "ASC" };
        // Sin orden elegido y con búsqueda: primero los que EMPIEZAN con lo buscado,
        // luego los que lo tienen en el nombre y al final los que coinciden por
        // genérico, marca o código.
        let por_relevancia = f.orden.and_then(columna_orden).is_none() && !buscar.is_empty();
        let orden = match f.orden.and_then(columna_orden) {
            Some(columna) => format!("{columna} {direccion}, p.nombre"),
            None if por_relevancia => {
                "(p.nombre LIKE ?) DESC, (p.nombre LIKE ?) DESC, p.nombre".to_string()
            }
            None => "p.nombre".to_string(),
        };
        let sql = format!("{select}{filtro} ORDER BY {orden} LIMIT ? OFFSET ?");
        let mut q = sqlx::query_as::<_, Producto>(&sql);
        for v in &valores {
            q = match v {
                Valor::Texto(t) => q.bind(t),
                Valor::Numero(n) => q.bind(n),
            };
        }
        if por_relevancia {
            q = q.bind(format!("{buscar}%")).bind(patron.clone());
        }
        let filas = q
            .bind(f.por_pagina)
            .bind(f.pagina.saturating_sub(1) * f.por_pagina)
            .fetch_all(db)
            .await?;
        Ok((filas, total))
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Producto>, sqlx::Error> {
        Self::buscar_en_sucursal(db, id, None).await
    }

    // Con el stock de una sucursal (None = de todas)
    pub async fn buscar_en_sucursal(
        db: &MySqlPool,
        id: u64,
        sucursal_id: Option<u64>,
    ) -> Result<Option<Producto>, sqlx::Error> {
        let select = select_productos(sucursal_id);
        sqlx::query_as(&format!("{select} WHERE p.id = ? AND p.deleted_at IS NULL"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    pub async fn buscar_con_eliminados(
        db: &MySqlPool,
        id: u64,
    ) -> Result<Option<Producto>, sqlx::Error> {
        sqlx::query_as(&format!("{} WHERE p.id = ?", select_productos(None)))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    // ¿Otro producto ya usa ese código de barras?
    pub async fn codigo_duplicado(
        db: &MySqlPool,
        codigo: &str,
        excepto_id: u64,
    ) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM productos WHERE codigo = ? AND id <> ? AND deleted_at IS NULL",
        )
        .bind(codigo)
        .bind(excepto_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    pub async fn crear(db: &MySqlPool, d: &DatosProducto) -> Result<u64, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO productos (codigo, nombre, nombre_comun, composicion, marca, distribuidora,
                unidad, registro_sanitario, pais_origen, descripcion, precio_compra, precio_venta, activo)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&d.codigo)
        .bind(&d.nombre)
        .bind(&d.nombre_comun)
        .bind(&d.composicion)
        .bind(&d.marca)
        .bind(&d.distribuidora)
        .bind(&d.unidad)
        .bind(&d.registro_sanitario)
        .bind(&d.pais_origen)
        .bind(&d.descripcion)
        .bind(d.precio_compra)
        .bind(d.precio_venta)
        .bind(d.activo)
        .execute(db)
        .await?;
        Ok(r.last_insert_id())
    }

    pub async fn actualizar(db: &MySqlPool, id: u64, d: &DatosProducto) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE productos SET codigo = ?, nombre = ?, nombre_comun = ?, composicion = ?, marca = ?,
                distribuidora = ?, unidad = ?, registro_sanitario = ?, pais_origen = ?, descripcion = ?,
                precio_compra = ?, precio_venta = ?, activo = ?
             WHERE id = ?",
        )
        .bind(&d.codigo)
        .bind(&d.nombre)
        .bind(&d.nombre_comun)
        .bind(&d.composicion)
        .bind(&d.marca)
        .bind(&d.distribuidora)
        .bind(&d.unidad)
        .bind(&d.registro_sanitario)
        .bind(&d.pais_origen)
        .bind(&d.descripcion)
        .bind(d.precio_compra)
        .bind(d.precio_venta)
        .bind(d.activo)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn actualizar_precios(
        db: &MySqlPool,
        id: u64,
        precio_compra: f64,
        precio_venta: f64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE productos SET precio_compra = ?, precio_venta = ? WHERE id = ?")
            .bind(precio_compra)
            .bind(precio_venta)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    pub async fn actualizar_imagen(
        db: &MySqlPool,
        id: u64,
        imagen: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE productos SET imagen = ? WHERE id = ?")
            .bind(imagen)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // Soft delete
    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE productos SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE productos SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }
}
