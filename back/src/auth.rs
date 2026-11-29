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
