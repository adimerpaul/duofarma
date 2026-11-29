use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

#[derive(Serialize, FromRow)]
pub struct Sucursal {
    pub id: u64,
    pub nombre: String,
    pub direccion: Option<String>,
    pub telefono: Option<String>,
    pub activo: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
    pub usuarios: i64, // usuarios asignados (no eliminados)
}

#[derive(Deserialize, Serialize)]
pub struct DatosSucursal {
    pub nombre: String,
    pub direccion: Option<String>,
    pub telefono: Option<String>,
    pub activo: bool,
}

const SELECT: &str = "
    SELECT s.*,
           (SELECT COUNT(*) FROM usuarios u
             WHERE u.sucursal_id = s.id AND u.deleted_at IS NULL) AS usuarios
    FROM sucursales s";

impl Sucursal {
    pub async fn todas(db: &MySqlPool, eliminadas: bool) -> Result<Vec<Sucursal>, sqlx::Error> {
        let filtro = if eliminadas {
            "s.deleted_at IS NOT NULL"
        } else {
            "s.deleted_at IS NULL"
        };
        sqlx::query_as(&format!("{SELECT} WHERE {filtro} ORDER BY s.id"))
            .fetch_all(db)
            .await
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Sucursal>, sqlx::Error> {
        sqlx::query_as(&format!("{SELECT} WHERE s.id = ?"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    // Nombre de una sucursal (para mostrarlo en el encabezado)
    pub async fn nombre_de(db: &MySqlPool, id: Option<u64>) -> Result<Option<String>, sqlx::Error> {
        let Some(id) = id else { return Ok(None) };
        let fila: Option<(String,)> = sqlx::query_as("SELECT nombre FROM sucursales WHERE id = ?")
            .bind(id)
            .fetch_optional(db)
            .await?;
        Ok(fila.map(|(n,)| n))
    }

    // ¿Existe, está activa y no eliminada? (para asignarla a un usuario)
    pub async fn disponible(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sucursales WHERE id = ? AND activo = TRUE AND deleted_at IS NULL",
        )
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
            "SELECT COUNT(*) FROM sucursales WHERE nombre = ? AND id <> ? AND deleted_at IS NULL",
        )
        .bind(nombre)
        .bind(excepto_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    pub async fn crear(db: &MySqlPool, d: &DatosSucursal) -> Result<u64, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO sucursales (nombre, direccion, telefono, activo) VALUES (?, ?, ?, ?)",
        )
        .bind(&d.nombre)
        .bind(&d.direccion)
        .bind(&d.telefono)
        .bind(d.activo)
        .execute(db)
        .await?;
        Ok(r.last_insert_id())
    }

    pub async fn actualizar(db: &MySqlPool, id: u64, d: &DatosSucursal) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE sucursales SET nombre = ?, direccion = ?, telefono = ?, activo = ? WHERE id = ?",
        )
        .bind(&d.nombre)
        .bind(&d.direccion)
        .bind(&d.telefono)
        .bind(d.activo)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE sucursales SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE sucursales SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }
}
