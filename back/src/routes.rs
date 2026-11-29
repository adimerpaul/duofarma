use crate::auth;
use crate::controllers::{audit_controller, auth_controller, home_controller, token_controller, usuario_controller};
use axum::http::{header, HeaderValue, Method};
use axum::routing::{delete, get, post, put};
use axum::{middleware, Router};
use sqlx::MySqlPool;
use tower_http::cors::CorsLayer;

// Equivalente a routes/api.php
pub fn rutas(db: MySqlPool) -> Router {
    // Rutas públicas
    let publicas = Router::new()
        .route("/api", get(home_controller::index))
        .route("/api/login", post(auth_controller::login));

    // Solo administradores
    let admin = Router::new()
        .route("/api/usuarios", get(usuario_controller::index).post(usuario_controller::store))
        .route("/api/usuarios/eliminados", get(usuario_controller::eliminados))
        .route(
            "/api/usuarios/{id}",
            get(usuario_controller::show)
                .put(usuario_controller::update)
                .delete(usuario_controller::destroy),
        )
        .route("/api/usuarios/{id}/restore", put(usuario_controller::restore))
        .route("/api/audits", get(audit_controller::index))
        .route_layer(middleware::from_fn(auth::solo_admin));

    // Rutas protegidas (necesitan token) -> middleware('auth:sanctum')
    let protegidas = Router::new()
        .route("/api/me", get(auth_controller::me))
        .route("/api/me/password", put(auth_controller::cambiar_password))
        .route("/api/logout", post(auth_controller::logout))
        .route("/api/tokens", get(token_controller::index).delete(token_controller::destroy_all))
        .route("/api/tokens/{id}", delete(token_controller::destroy))
        .merge(admin)
        .route_layer(middleware::from_fn_with_state(db.clone(), auth::auth));

    publicas.merge(protegidas).layer(cors()).with_state(db)
}

// Permite que el front (Quasar) llame a la API desde otro puerto/dominio
fn cors() -> CorsLayer {
    let origenes: Vec<HeaderValue> = std::env::var("CORS_ORIGINS")
        .unwrap_or("http://localhost:9000".to_string())
        .split(',')
        .filter_map(|o| o.trim().parse().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origenes)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
}
