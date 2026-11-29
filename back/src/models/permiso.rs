use serde::Serialize;
use sqlx::{FromRow, MySqlPool};
use std::collections::HashMap;

// Modelo de la tabla permisos
#[derive(Serialize, FromRow)]
pub struct Permiso {
    pub id: u64,
    pub nombre: String,
    pub modulo: String,
    pub descripcion: Option<String>,
    pub orden: u32,
}

impl Permiso {
    // Todo el catálogo, en el orden de catalogo_permisos.rs
    pub async fn todos(db: &MySqlPool) -> Result<Vec<Permiso>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM permisos ORDER BY orden, id")
            .fetch_all(db)
            .await
    }

    // Crea o actualiza un permiso del catálogo (lo usa el seeder)
    pub async fn guardar(
        db: &MySqlPool,
        nombre: &str,
        modulo: &str,
        descripcion: &str,
        orden: u32,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO permisos (nombre, modulo, descripcion, orden) VALUES (?, ?, ?, ?)
             ON DUPLICATE KEY UPDATE modulo = VALUES(modulo), descripcion = VALUES(descripcion),
                                     orden = VALUES(orden)",
        )
        .bind(nombre)
        .bind(modulo)
        .bind(descripcion)
        .bind(orden)
        .execute(db)
        .await?;
        Ok(())
    }

    // Da al usuario todos los permisos del catálogo (no quita ninguno)
    pub async fn asignar_todos(db: &MySqlPool, usuario_id: u64) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT IGNORE INTO usuario_permiso (usuario_id, permiso_id)
             SELECT ?, id FROM permisos",
        )
        .bind(usuario_id)
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn total(db: &MySqlPool) -> Result<i64, sqlx::Error> {
        let (total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM permisos")
            .fetch_one(db)
            .await?;
        Ok(total)
    }

    // ¿El usuario tiene este permiso asignado?
    pub async fn usuario_tiene(
        db: &MySqlPool,
        usuario_id: u64,
        nombre: &str,
    ) -> Result<bool, sqlx::Error> {
        let (cantidad,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM usuario_permiso up
             JOIN permisos p ON p.id = up.permiso_id
             WHERE up.usuario_id = ? AND p.nombre = ?",
        )
        .bind(usuario_id)
        .bind(nombre)
        .fetch_one(db)
        .await?;
        Ok(cantidad > 0)
    }

    // Nombres de los permisos de un usuario
    pub async fn nombres_de(db: &MySqlPool, usuario_id: u64) -> Result<Vec<String>, sqlx::Error> {
        let filas: Vec<(String,)> = sqlx::query_as(
            "SELECT p.nombre FROM usuario_permiso up
             JOIN permisos p ON p.id = up.permiso_id
             WHERE up.usuario_id = ? ORDER BY p.orden, p.id",
        )
        .bind(usuario_id)
        .fetch_all(db)
        .await?;
        Ok(filas.into_iter().map(|(n,)| n).collect())
    }

    // Ids de los permisos asignados a un usuario
    pub async fn ids_de(db: &MySqlPool, usuario_id: u64) -> Result<Vec<u64>, sqlx::Error> {
        let filas: Vec<(u64,)> =
            sqlx::query_as("SELECT permiso_id FROM usuario_permiso WHERE usuario_id = ?")
                .bind(usuario_id)
                .fetch_all(db)
                .await?;
        Ok(filas.into_iter().map(|(id,)| id).collect())
    }

    // Cantidad de permisos asignados por usuario (para la tabla)
    pub async fn conteo_por_usuario(db: &MySqlPool) -> Result<HashMap<u64, i64>, sqlx::Error> {
        let filas: Vec<(u64, i64)> =
            sqlx::query_as("SELECT usuario_id, COUNT(*) FROM usuario_permiso GROUP BY usuario_id")
                .fetch_all(db)
                .await?;
        Ok(filas.into_iter().collect())
    }

    // Reemplaza todos los permisos del usuario por los recibidos (sync)
    pub async fn sincronizar(
        db: &MySqlPool,
        usuario_id: u64,
        permiso_ids: &[u64],
    ) -> Result<(), sqlx::Error> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM usuario_permiso WHERE usuario_id = ?")
            .bind(usuario_id)
            .execute(&mut *tx)
            .await?;
        for permiso_id in permiso_ids {
            // INSERT ... SELECT ignora ids que no existan en el catálogo
            sqlx::query(
                "INSERT IGNORE INTO usuario_permiso (usuario_id, permiso_id)
                 SELECT ?, id FROM permisos WHERE id = ?",
            )
            .bind(usuario_id)
            .bind(permiso_id)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await
    }
}
