use crate::peticion::InfoPeticion;
use serde_json::Value;
use sqlx::MySqlPool;

// Tabla audits (como laravel-auditing). No tiene pantalla en el sistema:
// la revisa directamente el administrador de la base de datos.
pub struct Audit;

impl Audit {
    // Guarda un registro de auditoría
    pub async fn registrar(
        db: &MySqlPool,
        info: &InfoPeticion,
        evento: &str,
        tabla: &str,
        registro_id: u64,
        antes: Option<Value>,
        despues: Option<Value>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO audits (usuario_id, evento, tabla, registro_id, old_values, new_values, url, ip, user_agent)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(info.usuario_id)
        .bind(evento)
        .bind(tabla)
        .bind(registro_id)
        .bind(antes.map(|v| v.to_string()))
        .bind(despues.map(|v| v.to_string()))
        .bind(&info.url)
        .bind(&info.ip)
        .bind(&info.user_agent)
        .execute(db)
        .await?;
        Ok(())
    }
}
