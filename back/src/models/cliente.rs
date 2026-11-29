use crate::errors::AppError;
use axum::http::StatusCode;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};

// CI/NIT del cliente por defecto "S/N" (lo crea una migración)
pub const CI_SN: &str = "0";

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

#[derive(Serialize, FromRow)]
pub struct Cliente {
    pub id: u64,
    pub nombre: String,
    pub ci_nit: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
    pub ventas: i64,
    pub total_vendido: f64,
}

#[derive(Deserialize, Serialize)]
pub struct DatosCliente {
    pub nombre: String,
    pub ci_nit: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
}

// Con cuántas ventas activas tiene y cuánto se le vendió
const SELECT: &str = "
    SELECT c.*,
           CAST(COUNT(v.id) AS SIGNED) AS ventas,
           CAST(COALESCE(SUM(v.total), 0) AS DOUBLE) AS total_vendido
    FROM clientes c
    LEFT JOIN ventas v ON v.cliente_id = c.id AND v.estado = 'ACTIVO'";

impl Cliente {
    // Búsqueda por nombre o CI/NIT (los más parecidos primero)
    pub async fn buscar_texto(
        db: &MySqlPool,
        buscar: &str,
        eliminados: bool,
        limite: u64,
    ) -> Result<Vec<Cliente>, sqlx::Error> {
        let filtro = if eliminados {
            "c.deleted_at IS NOT NULL"
        } else {
            "c.deleted_at IS NULL"
        };
        let buscar = buscar.trim();
        let patron = format!("%{buscar}%");
        sqlx::query_as(&format!(
            "{SELECT} WHERE {filtro} AND (? = '' OR c.nombre LIKE ? OR c.ci_nit LIKE ?)
             GROUP BY c.id
             ORDER BY (c.ci_nit = ?) DESC, c.nombre
             LIMIT ?"
        ))
        .bind(buscar)
        .bind(&patron)
        .bind(&patron)
        .bind(buscar)
        .bind(limite)
        .fetch_all(db)
        .await
    }

    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Cliente>, sqlx::Error> {
        sqlx::query_as(&format!("{SELECT} WHERE c.id = ? GROUP BY c.id"))
            .bind(id)
            .fetch_optional(db)
            .await
    }

    async fn por_ci_nit(
        db: &MySqlPool,
        ci_nit: &str,
    ) -> Result<Option<(u64, String)>, sqlx::Error> {
        sqlx::query_as(
            "SELECT id, nombre FROM clientes WHERE ci_nit = ? AND deleted_at IS NULL ORDER BY id LIMIT 1",
        )
        .bind(ci_nit)
        .fetch_optional(db)
        .await
    }

    // Cliente de una venta -> (id, nombre).
    // CI/NIT vacío o "0" = S/N. Si el CI/NIT existe se usa ese cliente (y se
    // actualiza su nombre/email si cambiaron); si no, se registra uno nuevo.
    pub async fn para_venta(
        db: &MySqlPool,
        ci_nit: Option<&str>,
        nombre: Option<&str>,
        email: Option<&str>,
    ) -> Result<(u64, String), AppError> {
        let ci = ci_nit.map(str::trim).unwrap_or("");
        let nombre = nombre
            .map(|n| n.trim().to_uppercase())
            .filter(|n| !n.is_empty());
        let email = email.map(str::trim).filter(|e| !e.is_empty());
        if email.is_some_and(|e| !e.contains('@')) {
            return Err(invalido("Email del cliente inválido"));
        }

        if ci.is_empty() || ci == CI_SN {
            if let Some(sn) = Cliente::por_ci_nit(db, CI_SN).await? {
                return Ok(sn);
            }
            // Por si borraron el cliente S/N de la base
            let id = sqlx::query("INSERT INTO clientes (nombre, ci_nit) VALUES ('S/N', ?)")
                .bind(CI_SN)
                .execute(db)
                .await?
                .last_insert_id();
            return Ok((id, "S/N".to_string()));
        }

        if let Some((id, actual)) = Cliente::por_ci_nit(db, ci).await? {
            let Some(nombre) = nombre else {
                return Ok((id, actual));
            };
            sqlx::query("UPDATE clientes SET nombre = ?, email = COALESCE(?, email) WHERE id = ?")
                .bind(&nombre)
                .bind(email)
                .bind(id)
                .execute(db)
                .await?;
            return Ok((id, nombre));
        }

        let nombre = nombre.ok_or_else(|| invalido("Escriba el nombre del cliente"))?;
        let id = sqlx::query("INSERT INTO clientes (nombre, ci_nit, email) VALUES (?, ?, ?)")
            .bind(&nombre)
            .bind(ci)
            .bind(email)
            .execute(db)
            .await?
            .last_insert_id();
        Ok((id, nombre))
    }

    pub async fn ci_nit_duplicado(
        db: &MySqlPool,
        ci_nit: &str,
        excepto_id: u64,
    ) -> Result<bool, sqlx::Error> {
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM clientes WHERE ci_nit = ? AND id <> ? AND deleted_at IS NULL",
        )
        .bind(ci_nit)
        .bind(excepto_id)
        .fetch_one(db)
        .await?;
        Ok(n > 0)
    }

    pub async fn crear(db: &MySqlPool, d: &DatosCliente) -> Result<u64, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO clientes (nombre, ci_nit, telefono, email, direccion)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&d.nombre)
        .bind(&d.ci_nit)
        .bind(&d.telefono)
        .bind(&d.email)
        .bind(&d.direccion)
        .execute(db)
        .await?;
        Ok(r.last_insert_id())
    }

    pub async fn actualizar(db: &MySqlPool, id: u64, d: &DatosCliente) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE clientes SET nombre = ?, ci_nit = ?, telefono = ?, email = ?, direccion = ?
             WHERE id = ?",
        )
        .bind(&d.nombre)
        .bind(&d.ci_nit)
        .bind(&d.telefono)
        .bind(&d.email)
        .bind(&d.direccion)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE clientes SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let r = sqlx::query(
            "UPDATE clientes SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(r.rows_affected() > 0)
    }
}
