use chrono::NaiveDateTime;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Modelo de la tabla personal_access_tokens
#[derive(Serialize, FromRow)]
pub struct Token {
    pub id: u64,
    pub usuario_id: u64,
    pub nombre: String,
    pub last_used_at: Option<NaiveDateTime>,
    pub expires_at: Option<NaiveDateTime>, // None = no vence (dura hasta el logout)
    pub created_at: NaiveDateTime,
}

impl Token {
    // $usuario->createToken('nombre'). La sesión no vence: dura hasta cerrar sesión.
    pub async fn crear(
        db: &MySqlPool,
        usuario_id: u64,
        nombre: &str,
        hash: &str,
    ) -> Result<u64, sqlx::Error> {
        let resultado = sqlx::query(
            "INSERT INTO personal_access_tokens (usuario_id, nombre, token, expires_at)
             VALUES (?, ?, ?, NULL)",
        )
        .bind(usuario_id)
        .bind(nombre)
        .bind(hash)
        .execute(db)
        .await?;
        Ok(resultado.last_insert_id())
    }

    // Devuelve (token_id, usuario_id) si el token existe, no expiró
    // y el usuario no está eliminado ni bloqueado
    pub async fn buscar_valido(
        db: &MySqlPool,
        hash: &str,
    ) -> Result<Option<(u64, u64)>, sqlx::Error> {
        sqlx::query_as(
            "SELECT t.id, t.usuario_id
             FROM personal_access_tokens t
             JOIN usuarios u ON u.id = t.usuario_id
             WHERE t.token = ? AND (t.expires_at IS NULL OR t.expires_at > NOW())
               AND u.deleted_at IS NULL AND u.bloqueado = FALSE",
        )
        .bind(hash)
        .fetch_optional(db)
        .await
    }

    pub async fn marcar_uso(db: &MySqlPool, id: u64) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE personal_access_tokens SET last_used_at = NOW() WHERE id = ?")
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // $usuario->tokens
    pub async fn de_usuario(db: &MySqlPool, usuario_id: u64) -> Result<Vec<Token>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM personal_access_tokens WHERE usuario_id = ? ORDER BY id DESC")
            .bind(usuario_id)
            .fetch_all(db)
            .await
    }

    // Borra un token -> ese dispositivo queda desconectado
    pub async fn eliminar(db: &MySqlPool, id: u64, usuario_id: u64) -> Result<bool, sqlx::Error> {
        let resultado =
            sqlx::query("DELETE FROM personal_access_tokens WHERE id = ? AND usuario_id = ?")
                .bind(id)
                .bind(usuario_id)
                .execute(db)
                .await?;
        Ok(resultado.rows_affected() > 0)
    }

    // $usuario->tokens()->delete() -> cierra sesión en todos los dispositivos
    pub async fn eliminar_de_usuario(db: &MySqlPool, usuario_id: u64) -> Result<u64, sqlx::Error> {
        let resultado = sqlx::query("DELETE FROM personal_access_tokens WHERE usuario_id = ?")
            .bind(usuario_id)
            .execute(db)
            .await?;
        Ok(resultado.rows_affected())
    }
}
