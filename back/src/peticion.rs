use crate::auth::UsuarioAuth;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use std::convert::Infallible;
use std::net::SocketAddr;

// Datos de la petición que se guardan en la auditoría
pub struct InfoPeticion {
    pub usuario_id: Option<u64>,
    pub ip: String,
    pub user_agent: String,
    pub url: String,
}

// Esto permite recibir "info: InfoPeticion" en cualquier controlador
impl<S: Send + Sync> FromRequestParts<S> for InfoPeticion {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(InfoPeticion {
            usuario_id: parts.extensions.get::<UsuarioAuth>().map(|u| u.usuario_id),
            // Detrás de nginx, la IP real viene en el header X-Real-IP
            ip: parts
                .headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(|v| v.to_string())
                .or_else(|| {
                    parts
                        .extensions
                        .get::<ConnectInfo<SocketAddr>>()
                        .map(|c| c.0.ip().to_string())
                })
                .unwrap_or_default(),
            user_agent: parts
                .headers
                .get("user-agent")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .chars()
                .take(255)
                .collect(),
            url: parts.uri.to_string(),
        })
    }
}
