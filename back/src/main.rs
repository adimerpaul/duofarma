mod archivos;
mod auth;
mod catalogo_permisos;
mod controllers;
mod database;
mod errors;
mod fotos_productos;
mod models;
mod peticion;
mod routes;
mod seeder;

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    // 1. Leer el archivo .env
    dotenvy::dotenv().ok();

    // 2. Conectar a MySQL (crea la base, corre migraciones y crea el admin)
    let db = database::conectar().await;

    // 3. Cargar las rutas
    let app = routes::rutas(db);

    // 4. Levantar el servidor (con la IP del cliente, para la auditoría)
    let direccion = std::env::var("APP_ADDR").unwrap_or("127.0.0.1:8000".to_string());
    let listener = tokio::net::TcpListener::bind(&direccion)
        .await
        .unwrap_or_else(|e| {
            eprintln!("No se pudo usar {direccion}: {e}");
            eprintln!(
                "¿Ya hay otro servidor corriendo en ese puerto? Ciérralo o cambia APP_ADDR en .env"
            );
            std::process::exit(1);
        });
    println!("DuoFarma API en http://{direccion}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
