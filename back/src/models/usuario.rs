use chrono::NaiveDateTime;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Contraseña que se pone al restablecer (el usuario debe cambiarla al entrar)
pub const PASSWORD_POR_DEFECTO: &str = "123456";

// Modelo Usuario (como app/Models/User.php)
#[derive(Serialize, FromRow, Clone)]
pub struct Usuario {
    pub id: u64,
    pub nombre: String,
    pub username: String,
    pub email: Option<String>,
    pub celular: Option<String>,
    pub ci: Option<String>,
    pub sucursal_id: Option<u64>, // sucursal donde trabaja
    pub avatar: Option<String>,
    #[serde(skip_serializing)] // nunca se muestra en el JSON (como $hidden)
    pub password: String,
    pub bloqueado: bool,
    pub debe_cambiar_password: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
}

// Datos editables de un usuario (crear / actualizar)
pub struct DatosUsuario<'a> {
    pub nombre: &'a str,
    pub username: &'a str,
    pub email: Option<&'a str>,
    pub celular: Option<&'a str>,
    pub ci: Option<&'a str>,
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
        sqlx::query_as(
            "SELECT * FROM usuarios WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC",
        )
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
    pub async fn buscar_para_login(
        db: &MySqlPool,
        usuario: &str,
    ) -> Result<Option<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE username = ? OR email = ? LIMIT 1")
            .bind(usuario)
            .bind(usuario)
            .fetch_optional(db)
            .await
    }

    // ¿Ya existe otro usuario (también eliminado) con ese username, email o CI?
    pub async fn duplicado(
        db: &MySqlPool,
        datos: &DatosUsuario<'_>,
        excepto_id: u64,
    ) -> Result<Option<&'static str>, sqlx::Error> {
        let campos = [
            (
                "username",
                Some(datos.username),
                "El nombre de usuario ya está registrado",
            ),
            ("email", datos.email, "El email ya está registrado"),
            ("ci", datos.ci, "La cédula de identidad ya está registrada"),
        ];
        for (columna, valor, mensaje) in campos {
            let Some(valor) = valor else { continue };
            let sql = format!("SELECT COUNT(*) FROM usuarios WHERE {columna} = ? AND id <> ?");
            let (cantidad,): (i64,) = sqlx::query_as(&sql)
                .bind(valor)
                .bind(excepto_id)
                .fetch_one(db)
                .await?;
            if cantidad > 0 {
                return Ok(Some(mensaje));
            }
        }
        Ok(None)
    }

    // Usuario::create([...]) -> devuelve el id nuevo
    pub async fn crear(
        db: &MySqlPool,
        datos: &DatosUsuario<'_>,
        password: &str,
        debe_cambiar_password: bool,
    ) -> Result<u64, sqlx::Error> {
        let resultado = sqlx::query(
            "INSERT INTO usuarios (nombre, username, email, celular, ci, password, debe_cambiar_password)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(datos.nombre)
        .bind(datos.username)
        .bind(datos.email)
        .bind(datos.celular)
        .bind(datos.ci)
        .bind(password)
        .bind(debe_cambiar_password)
        .execute(db)
        .await?;
        Ok(resultado.last_insert_id())
    }

    // $usuario->update([...])
    pub async fn actualizar(
        db: &MySqlPool,
        id: u64,
        datos: &DatosUsuario<'_>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE usuarios SET nombre = ?, username = ?, email = ?, celular = ?, ci = ?
             WHERE id = ?",
        )
        .bind(datos.nombre)
        .bind(datos.username)
        .bind(datos.email)
        .bind(datos.celular)
        .bind(datos.ci)
        .bind(id)
        .execute(db)
        .await?;
        Ok(())
    }

    // Cambia la sucursal donde trabaja el usuario
    pub async fn asignar_sucursal(
        db: &MySqlPool,
        id: u64,
        sucursal_id: u64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET sucursal_id = ? WHERE id = ?")
            .bind(sucursal_id)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // Cambia la contraseña (ya hasheada) y si debe cambiarla al entrar
    pub async fn actualizar_password(
        db: &MySqlPool,
        id: u64,
        password: &str,
        debe_cambiar_password: bool,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET password = ?, debe_cambiar_password = ? WHERE id = ?")
            .bind(password)
            .bind(debe_cambiar_password)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    pub async fn actualizar_avatar(
        db: &MySqlPool,
        id: u64,
        avatar: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET avatar = ? WHERE id = ?")
            .bind(avatar)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    pub async fn actualizar_bloqueo(
        db: &MySqlPool,
        id: u64,
        bloqueado: bool,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET bloqueado = ? WHERE id = ?")
            .bind(bloqueado)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // $usuario->delete() -> SOFT DELETE: solo marca la fecha
    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query(
            "UPDATE usuarios SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(resultado.rows_affected() > 0)
    }

    // $usuario->restore()
    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query(
            "UPDATE usuarios SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(id)
        .execute(db)
        .await?;
        Ok(resultado.rows_affected() > 0)
    }
}
