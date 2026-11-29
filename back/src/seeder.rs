// Datos iniciales del sistema (como DatabaseSeeder de Laravel).
// Corre en cada arranque y no duplica nada:
//  1. Sincroniza la tabla `permisos` con catalogo_permisos.rs
//  2. Crea los administradores que falten
//  3. Da a los administradores todos los permisos (también los nuevos)
use crate::catalogo_permisos::MODULOS;
use crate::models::permiso::Permiso;
use crate::models::usuario::{DatosUsuario, Usuario};
use sqlx::MySqlPool;
use std::env;

// Administradores de la farmacia: tienen todos los permisos. La primera vez
// entran con su número de CI como contraseña y el sistema les pide una nueva.
const ADMINISTRADORES: &[(&str, &str, &str)] = &[
    // (nombre, usuario, CI)
    ("Brenda Natividad Coronel Martinez", "brenda", "5757923"),
];

pub async fn ejecutar(db: &MySqlPool) {
    sincronizar_permisos(db).await;

    let mut admins = vec![administrador_del_sistema(db).await];
    for (nombre, username, ci) in ADMINISTRADORES {
        admins.push(administrador(db, nombre, username, ci).await);
    }
    for id in admins.into_iter().flatten() {
        Permiso::asignar_todos(db, id)
            .await
            .expect("Seeder: no se pudieron asignar los permisos");
    }
}

// Crea o actualiza cada permiso del catálogo con su módulo, descripción y orden
async fn sincronizar_permisos(db: &MySqlPool) {
    let mut orden = 0;
    for (modulo, permisos) in MODULOS {
        for (nombre, descripcion) in *permisos {
            orden += 1;
            Permiso::guardar(db, nombre, modulo, descripcion, orden)
                .await
                .expect("Seeder: no se pudo guardar el permiso");
        }
    }

    // Avisa de permisos en la base que ya no están en el catálogo
    let catalogo: Vec<&str> = MODULOS
        .iter()
        .flat_map(|(_, p)| p.iter().map(|(n, _)| *n))
        .collect();
    for p in Permiso::todos(db).await.unwrap_or_default() {
        if !catalogo.contains(&p.nombre.as_str()) {
            println!(
                "Seeder: el permiso '{}' no está en catalogo_permisos.rs",
                p.nombre
            );
        }
    }
}

// Administrador técnico, con los datos del .env
async fn administrador_del_sistema(db: &MySqlPool) -> Option<u64> {
    let username = env::var("ADMIN_USERNAME").unwrap_or("admin".to_string());
    if let Some(id) = buscar(db, &username, None).await {
        return Some(id);
    }
    let password = env::var("ADMIN_PASSWORD").expect("Falta ADMIN_PASSWORD en .env");
    let datos = DatosUsuario {
        nombre: "Administrador",
        username: &username,
        email: None,
        celular: None,
        ci: None,
    };
    Some(crear(db, &datos, &password, false).await)
}

async fn administrador(db: &MySqlPool, nombre: &str, username: &str, ci: &str) -> Option<u64> {
    if let Some(id) = buscar(db, username, Some(ci)).await {
        return Some(id);
    }
    let datos = DatosUsuario {
        nombre,
        username,
        email: None,
        celular: None,
        ci: Some(ci),
    };
    // Contraseña inicial = CI, y debe cambiarla al entrar
    Some(crear(db, &datos, ci, true).await)
}

// Id del usuario (activo o eliminado) con ese username o CI
async fn buscar(db: &MySqlPool, username: &str, ci: Option<&str>) -> Option<u64> {
    let fila: Option<(u64,)> = sqlx::query_as(
        "SELECT id FROM usuarios WHERE username = ? OR (ci IS NOT NULL AND ci = ?) LIMIT 1",
    )
    .bind(username)
    .bind(ci)
    .fetch_optional(db)
    .await
    .expect("Seeder: no se pudo consultar usuarios");
    fila.map(|(id,)| id)
}

async fn crear(
    db: &MySqlPool,
    datos: &DatosUsuario<'_>,
    password: &str,
    debe_cambiar: bool,
) -> u64 {
    let hash = bcrypt::hash(password, 10).expect("Seeder: no se pudo cifrar la contraseña");
    let id = Usuario::crear(db, datos, &hash, debe_cambiar)
        .await
        .expect("Seeder: no se pudo crear el usuario");
    // Queda en la primera sucursal (la migración crea "CASA MATRIZ")
    sqlx::query("UPDATE usuarios SET sucursal_id = (SELECT MIN(id) FROM sucursales) WHERE id = ?")
        .bind(id)
        .execute(db)
        .await
        .expect("Seeder: no se pudo asignar la sucursal");
    println!("Seeder: usuario '{}' creado", datos.username);
    id
}
