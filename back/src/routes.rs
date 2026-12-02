use crate::archivos;
use crate::auth;
use crate::controllers::{
    auth_controller, cliente_controller, compra_controller, dashboard_controller, home_controller,
    producto_controller, proveedor_controller, sucursal_controller, token_controller,
    usuario_controller, venta_controller,
};
use crate::fotos_productos;
use axum::extract::DefaultBodyLimit;
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, header};
use axum::routing::{delete, get, post, put};
use axum::{Router, middleware};
use sqlx::MySqlPool;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::services::ServeDir;

// Equivalente a routes/api.php
pub fn rutas(db: MySqlPool) -> Router {
    // Rutas públicas
    let publicas = Router::new()
        .route("/", get(home_controller::pagina))
        .route("/logo.jpg", get(home_controller::logo))
        .route("/api", get(home_controller::index))
        .route("/api/login", post(auth_controller::login));

    // Rutas protegidas (necesitan token) -> middleware('auth:sanctum').
    // Cada controlador exige además su permiso (yo.exigir(...)).
    let protegidas = Router::new()
        // Mi cuenta
        .route(
            "/api/me",
            get(auth_controller::me).put(auth_controller::actualizar_perfil),
        )
        .route("/api/me/password", put(auth_controller::cambiar_password))
        .route("/api/me/avatar", post(auth_controller::subir_avatar))
        .route("/api/logout", post(auth_controller::logout))
        .route(
            "/api/tokens",
            get(token_controller::index).delete(token_controller::destroy_all),
        )
        .route("/api/tokens/{id}", delete(token_controller::destroy))
        // Usuarios
        .route(
            "/api/usuarios",
            get(usuario_controller::index).post(usuario_controller::store),
        )
        .route(
            "/api/usuarios/eliminados",
            get(usuario_controller::eliminados),
        )
        .route(
            "/api/usuarios/{id}",
            get(usuario_controller::show)
                .put(usuario_controller::update)
                .delete(usuario_controller::destroy),
        )
        .route(
            "/api/usuarios/{id}/restore",
            put(usuario_controller::restore),
        )
        .route(
            "/api/usuarios/{id}/reset-password",
            put(usuario_controller::reset_password),
        )
        .route(
            "/api/usuarios/{id}/bloqueo",
            put(usuario_controller::bloqueo),
        )
        .route(
            "/api/usuarios/{id}/avatar",
            post(usuario_controller::subir_avatar).delete(usuario_controller::quitar_avatar),
        )
        .route(
            "/api/usuarios/{id}/permisos",
            get(usuario_controller::permisos_de).put(usuario_controller::actualizar_permisos),
        )
        .route("/api/permisos", get(usuario_controller::permisos))
        // Productos
        .route(
            "/api/productos",
            get(producto_controller::index).post(producto_controller::store),
        )
        .route(
            "/api/productos/unidades",
            get(producto_controller::unidades),
        )
        .route(
            "/api/productos/parecidos",
            get(producto_controller::parecidos),
        )
        .route(
            "/api/productos/{id}",
            get(producto_controller::show)
                .put(producto_controller::update)
                .delete(producto_controller::destroy),
        )
        .route(
            "/api/productos/{id}/restore",
            put(producto_controller::restore),
        )
        .route(
            "/api/productos/{id}/precios",
            put(producto_controller::precios),
        )
        .route(
            "/api/productos/{id}/historial",
            get(producto_controller::historial),
        )
        .route(
            "/api/productos/{id}/imagen",
            post(producto_controller::subir_imagen).delete(producto_controller::quitar_imagen),
        )
        // Compras
        .route(
            "/api/compras",
            get(compra_controller::index).post(compra_controller::store),
        )
        .route("/api/compras/{id}", get(compra_controller::show))
        .route("/api/compras/{id}/anular", put(compra_controller::anular))
        // Vencimientos (lotes con stock por vencer / vencidos)
        .route("/api/vencimientos", get(compra_controller::vencimientos))
        // Clientes
        .route(
            "/api/clientes",
            get(cliente_controller::index).post(cliente_controller::store),
        )
        .route(
            "/api/clientes/{id}",
            put(cliente_controller::update).delete(cliente_controller::destroy),
        )
        .route(
            "/api/clientes/{id}/restore",
            put(cliente_controller::restore),
        )
        // Panel de inicio
        .route("/api/dashboard", get(dashboard_controller::index))
        // Ventas
        .route(
            "/api/ventas",
            get(venta_controller::index).post(venta_controller::store),
        )
        .route(
            "/api/ventas/movimientos",
            post(venta_controller::store_movimiento),
        )
        .route(
            "/api/ventas/lotes/{producto_id}",
            get(venta_controller::lotes),
        )
        .route("/api/ventas/{id}", get(venta_controller::show))
        .route("/api/ventas/{id}/anular", put(venta_controller::anular))
        // Proveedores
        .route(
            "/api/proveedores",
            get(proveedor_controller::index).post(proveedor_controller::store),
        )
        .route(
            "/api/proveedores/{id}",
            put(proveedor_controller::update).delete(proveedor_controller::destroy),
        )
        .route(
            "/api/proveedores/{id}/restore",
            put(proveedor_controller::restore),
        )
        // Sucursales
        .route(
            "/api/sucursales",
            get(sucursal_controller::index).post(sucursal_controller::store),
        )
        .route(
            "/api/sucursales/{id}",
            put(sucursal_controller::update).delete(sucursal_controller::destroy),
        )
        .route(
            "/api/sucursales/{id}/restore",
            put(sucursal_controller::restore),
        )
        .route_layer(middleware::from_fn_with_state(db.clone(), auth::auth));

    // Fotos subidas: /avatars/avatar_1_....jpg
    let archivos_publicos = Router::new()
        .nest_service(
            "/avatars",
            ServeDir::new(archivos::carpeta_uploads().join("avatars")),
        )
        // Fotos de productos: /img/productos/producto_1_....jpg
        .nest_service("/img/productos", ServeDir::new(fotos_productos::carpeta()));

    publicas
        .merge(protegidas)
        .layer(DefaultBodyLimit::max(archivos::MAX_SUBIDA_MB * 1024 * 1024))
        .layer(cors())
        .with_state(db)
        .merge(archivos_publicos)
}

// Permite que el front (Quasar) llame a la API desde otro puerto/dominio.
// Acepta cualquier puerto de localhost/127.0.0.1 (desarrollo) y los
// dominios de CORS_ORIGINS en el .env (producción), separados por coma.
fn cors() -> CorsLayer {
    let permitidos: Vec<String> = std::env::var("CORS_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .map(|o| o.trim().trim_end_matches('/').to_string())
        .filter(|o| !o.is_empty())
        .collect();

    let permitir = move |origen: &HeaderValue, _: &Parts| {
        let Ok(origen) = origen.to_str() else {
            return false;
        };
        let es_local = ["http://localhost", "http://127.0.0.1"].iter().any(|base| {
            origen == *base
                || origen
                    .strip_prefix(base)
                    .is_some_and(|r| r.starts_with(':'))
        });
        es_local || permitidos.iter().any(|p| p == origen)
    };

    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(permitir))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
}
