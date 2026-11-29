use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

#[derive(Serialize, FromRow)]
pub struct Proveedor {
    pub id: u64,
    pub nombre: String,
    pub nit: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub contacto: Option<String>,
    pub activo: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
    pub compras: i64,
    pub total_comprado: f64,
}

#[derive(Deserialize, Serialize)]
pub struct DatosProveedor {
    pub nombre: String,
    pub nit: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub contacto: Option<String>,
    pub activo: bool,
}

// Con cuántas compras activas tiene y cuánto se le compró
const SELECT: &str = "
    SELECT p.*,
           CAST(COUNT(c.id) AS SIGNED) AS compras,
           CAST(COALESCE(SUM(c.total), 0) AS DOUBLE) AS total_comprado
    FROM proveedores p
    LEFT JOIN compras c ON c.proveedor_id = p.id AND c.estado = 'ACTIVO'";

impl Proveedor {
    pub async fn todos(db: &MySqlPool, eliminados: bool) -> Result<Vec<Proveedor>, sqlx::Error> {
        let filtro = if eliminados {
            "p.deleted_at IS NOT NULL"
        } else {
            "p.deleted_at IS NULL"
        };
        sqlx::query_as(&format!(
            "{SELECT} WHERE {filtro} GROUP BY p.id ORDER BY p.nombre"
        ))
        .fetch_all(db)
        .await
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Proveedor>, sqlx::Error> {
        sqlx::query_as(&format!("{SELECT} WHERE p.id = ? GROUP BY p.id"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    // ¿Existe y no está eliminado?
    pub async fn existe(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM proveedores WHERE id = ? AND deleted_at IS NULL")
                .bind(id)
                .fetch_one(db)
                .await?;
        Ok(n > 0)
    }

    pub async fn nombre_duplicado(
        db: &MySqlPool,
        nombre: &str,
        excepto_id: u64,
    ) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM proveedores WHERE nombre = ? AND id <> ? AND deleted_at IS NULL",
        )
        .bind(nombre)
        .bind(excepto_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    pub async fn crear(db: &MySqlPool, d: &DatosProveedor) -> Result<u64, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO proveedores (nombre, nit, telefono, email, direccion, contacto, activo)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&d.nombre)
        .bind(&d.nit)
        .bind(&d.telefono)
        .bind(&d.email)
        .bind(&d.direccion)
        .bind(&d.contacto)
        .bind(d.activo)
        .execute(db)
        .await?;
        Ok(r.last_insert_id())
    }

    pub async fn actualizar(
        db: &MySqlPool,
        id: u64,
        d: &DatosProveedor,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE proveedores SET nombre = ?, nit = ?, telefono = ?, email = ?, direccion = ?,
                contacto = ?, activo = ?
             WHERE id = ?",
        )
        .bind(&d.nombre)
        .bind(&d.nit)
        .bind(&d.telefono)
        .bind(&d.email)
        .bind(&d.direccion)
        .bind(&d.contacto)
        .bind(d.activo)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE proveedores SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE proveedores SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }
}
