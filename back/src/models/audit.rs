use crate::peticion::InfoPeticion;
use chrono::NaiveDateTime;
use serde_json::{json, Value};
use sqlx::{FromRow, MySqlPool};

// Modelo de la tabla audits
#[derive(FromRow)]
pub struct Audit {
    id: u64,
    usuario_id: Option<u64>,
    evento: String,
    tabla: String,
    registro_id: Option<u64>,
    old_values: Option<String>,
    new_values: Option<String>,
    url: String,
    ip: String,
    user_agent: String,
    created_at: NaiveDateTime,
}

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

    // Los últimos 100 registros
    pub async fn recientes(db: &MySqlPool) -> Result<Vec<Value>, sqlx::Error> {
        let filas: Vec<Audit> = sqlx::query_as("SELECT * FROM audits ORDER BY id DESC LIMIT 100")
            .fetch_all(db)
            .await?;

        Ok(filas
            .into_iter()
            .map(|a| {
                json!({
                    "id": a.id,
                    "usuario_id": a.usuario_id,
                    "evento": a.evento,
                    "tabla": a.tabla,
                    "registro_id": a.registro_id,
                    "old_values": texto_a_json(a.old_values),
                    "new_values": texto_a_json(a.new_values),
                    "url": a.url,
                    "ip": a.ip,
                    "user_agent": a.user_agent,
                    "created_at": a.created_at,
                })
            })
            .collect())
    }
}

// Convierte el texto guardado de vuelta a JSON
fn texto_a_json(texto: Option<String>) -> Value {
    texto
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}
