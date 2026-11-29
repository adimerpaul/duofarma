use crate::models::usuario::Usuario;
use sqlx::migrate::MigrateDatabase;
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySql, MySqlPool};
use std::env;

pub async fn conectar() -> MySqlPool {
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        env::var("DB_USERNAME").expect("Falta DB_USERNAME en .env"),
        env::var("DB_PASSWORD").unwrap_or_default(),
        env::var("DB_HOST").unwrap_or("127.0.0.1".to_string()),
        env::var("DB_PORT").unwrap_or("3306".to_string()),
        env::var("DB_DATABASE").unwrap_or("duofarma".to_string()),
    );

    // Si la base de datos no existe, la crea
    if !MySql::database_exists(&url).await.unwrap() {
        println!("Creando base de datos...");
        MySql::create_database(&url).await.unwrap();
    }

    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("No se pudo conectar a MySQL");

    // Corre las migraciones de /migrations (como php artisan migrate)
    sqlx::migrate!().run(&db).await.expect("Error en las migraciones");

    crear_admin(&db).await;

    println!("Conectado a MySQL");
    db
}

// Seeder: si no hay ningún usuario, crea el administrador con los datos del .env
async fn crear_admin(db: &MySqlPool) {
    let (cantidad,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM usuarios")
        .fetch_one(db)
        .await
        .unwrap();
    if cantidad > 0 {
        return;
    }

    let username = env::var("ADMIN_USERNAME").unwrap_or("admin".to_string());
    let password = env::var("ADMIN_PASSWORD").expect("Falta ADMIN_PASSWORD en .env");
    let hash = bcrypt::hash(&password, 10).unwrap();
    Usuario::crear(db, "Administrador", &username, None, &hash, "ADMIN")
        .await
        .expect("No se pudo crear el administrador");
    println!("Usuario administrador '{username}' creado");
}
