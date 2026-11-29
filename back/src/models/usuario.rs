use chrono::NaiveDateTime;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

pub const ROLES: [&str; 2] = ["ADMIN", "VENDEDOR"];

// Modelo Usuario (como app/Models/User.php)
#[derive(Serialize, FromRow)]
pub struct Usuario {
    pub id: u64,
    pub nombre: String,
    pub username: String,
    pub email: Option<String>,
    #[serde(skip_serializing)] // nunca se muestra en el JSON (como $hidden)
    pub password: String,
    pub rol: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
}

impl Usuario {
    // Usuario::all() -> solo los que NO están eliminados
    pub async fn todos(db: &MySqlPool) -> Result<Vec<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE deleted_at IS NULL ORDER BY nombre")
            .fetch_all(db)
            .await
    }

    // Usuario::onlyTrashed()->get()
    pub async fn eliminados(db: &MySqlPool) -> Result<Vec<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC")
            .fetch_all(db)
            .await
    }

    // Usuario::find($id)
    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE id = ? AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(db)
            .await
    }

    // Para el login: busca por username o email (incluye eliminados)
    pub async fn buscar_para_login(db: &MySqlPool, usuario: &str) -> Result<Option<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE username = ? OR email = ? LIMIT 1")
            .bind(usuario)
            .bind(usuario)
            .fetch_optional(db)
            .await
    }

    // ¿Ya existe otro usuario (también eliminado) con ese username o email?
    pub async fn existe(
        db: &MySqlPool,
        username: &str,
        email: Option<&str>,
        excepto_id: u64,
    ) -> Result<Option<&'static str>, sqlx::Error> {
        let (por_username,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM usuarios WHERE username = ? AND id <> ?")
                .bind(username)
                .bind(excepto_id)
                .fetch_one(db)
                .await?;
        if por_username > 0 {
            return Ok(Some("El nombre de usuario ya está registrado"));
        }
        if let Some(email) = email {
            let (por_email,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM usuarios WHERE email = ? AND id <> ?")
                .bind(email)
                .bind(excepto_id)
                .fetch_one(db)
                .await?;
            if por_email > 0 {
                return Ok(Some("El email ya está registrado"));
            }
        }
        Ok(None)
    }

    // Usuario::create([...]) -> devuelve el id nuevo
    pub async fn crear(
        db: &MySqlPool,
        nombre: &str,
        username: &str,
        email: Option<&str>,
        password: &str,
        rol: &str,
    ) -> Result<u64, sqlx::Error> {
        let resultado =
            sqlx::query("INSERT INTO usuarios (nombre, username, email, password, rol) VALUES (?, ?, ?, ?, ?)")
                .bind(nombre)
                .bind(username)
                .bind(email)
                .bind(password)
                .bind(rol)
                .execute(db)
                .await?;
        Ok(resultado.last_insert_id())
    }

    // $usuario->update([...])
    pub async fn actualizar(
        db: &MySqlPool,
        id: u64,
        nombre: &str,
        username: &str,
        email: Option<&str>,
        password: &str,
        rol: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET nombre = ?, username = ?, email = ?, password = ?, rol = ? WHERE id = ?")
            .bind(nombre)
            .bind(username)
            .bind(email)
            .bind(password)
            .bind(rol)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // Cambia solo la contraseña (ya hasheada)
    pub async fn actualizar_password(db: &MySqlPool, id: u64, password: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET password = ? WHERE id = ?")
            .bind(password)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // $usuario->delete() -> SOFT DELETE: solo marca la fecha
    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query("UPDATE usuarios SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL")
            .bind(id)
            .execute(db)
            .await?;
        Ok(resultado.rows_affected() > 0)
    }

    // $usuario->restore()
    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query("UPDATE usuarios SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL")
            .bind(id)
            .execute(db)
            .await?;
        Ok(resultado.rows_affected() > 0)
    }
}
