use crate::errors::AppError;
use crate::models::permiso::Permiso;
use crate::models::token::Token;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

// El usuario dueño del token (como auth()->user() en Laravel)
#[derive(Clone)]
pub struct UsuarioAuth {
    pub usuario_id: u64,
    pub token_id: u64,
}

impl UsuarioAuth {
    // Como $this->authorize(): sin roles, cada usuario puede solo lo que tiene asignado
    pub async fn exigir(&self, db: &MySqlPool, permiso: &str) -> Result<(), AppError> {
        if Permiso::usuario_tiene(db, self.usuario_id, permiso).await? {
            return Ok(());
        }
        Err(AppError::new(
            StatusCode::FORBIDDEN,
            &format!("No tienes el permiso \"{permiso}\""),
        ))
    }

    // Sucursal en la que se trabaja (inventario, compras, ventas, vencimientos).
    // Sin pedir ninguna -> la del usuario. Otra distinta exige "Todas las Sucursales".
    pub async fn sucursal(&self, db: &MySqlPool, pedida: Option<u64>) -> Result<u64, AppError> {
        let (propia,): (Option<u64>,) =
            sqlx::query_as("SELECT sucursal_id FROM usuarios WHERE id = ?")
                .bind(self.usuario_id)
                .fetch_one(db)
                .await?;
        match (pedida.filter(|&id| id > 0), propia) {
            (None, Some(propia)) => Ok(propia),
            (Some(id), Some(propia)) if id == propia => Ok(propia),
            (None, None) => Err(AppError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Tu usuario no tiene sucursal asignada. Pide que te asignen una en Usuarios.",
            )),
            (Some(id), _) => {
                self.exigir(db, "Todas las Sucursales").await?;
                let (n,): (i64,) = sqlx::query_as(
                    "SELECT COUNT(*) FROM sucursales WHERE id = ? AND deleted_at IS NULL",
                )
                .bind(id)
                .fetch_one(db)
                .await?;
                if n == 0 {
                    return Err(AppError::new(
                        StatusCode::NOT_FOUND,
                        "La sucursal no existe o fue eliminada",
                    ));
                }
                Ok(id)
            }
        }
    }

    // ¿Puede ver lo de todas las sucursales a la vez?
    pub async fn todas_las_sucursales(&self, db: &MySqlPool) -> Result<bool, AppError> {
        Ok(Permiso::usuario_tiene(db, self.usuario_id, "Todas las Sucursales").await?)
    }
}

// Genera un token aleatorio de 64 caracteres
pub fn generar_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

// En la base se guarda el HASH del token, no el token (igual que Sanctum)
pub fn hash_token(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

// Middleware: como ->middleware('auth:sanctum')
pub async fn auth(
    State(db): State<MySqlPool>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let no_autorizado = || AppError::new(StatusCode::UNAUTHORIZED, "Sesión inválida o expirada");

    let token = req
        .headers()
        .get("Authorization")
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.strip_prefix("Bearer "))
        .ok_or_else(no_autorizado)?;

    // Token vencido, revocado, o usuario eliminado/bloqueado -> 401
    let (token_id, usuario_id) = Token::buscar_valido(&db, &hash_token(token))
        .await?
        .ok_or_else(no_autorizado)?;

    Token::marcar_uso(&db, token_id).await?;

    req.extensions_mut().insert(UsuarioAuth {
        usuario_id,
        token_id,
    });
    Ok(next.run(req).await)
}
