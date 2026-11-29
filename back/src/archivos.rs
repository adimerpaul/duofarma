use crate::errors::AppError;
use axum::extract::Multipart;
use axum::http::StatusCode;
use image::{DynamicImage, ImageDecoder, ImageReader};
use std::io::Cursor;
use std::path::PathBuf;

// Tamaño máximo que se acepta al subir (antes de reducirla)
pub const MAX_SUBIDA_MB: usize = 10;
// Las fotos se guardan como máximo de 400x400 px
const LADO_MAXIMO: u32 = 400;

// Carpeta donde se guardan los archivos subidos (UPLOADS_DIR en .env)
pub fn carpeta_uploads() -> PathBuf {
    PathBuf::from(std::env::var("UPLOADS_DIR").unwrap_or("uploads".to_string()))
}

fn carpeta_avatars() -> PathBuf {
    carpeta_uploads().join("avatars")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

// Lee el campo "avatar" de un formulario multipart
pub async fn leer_imagen(mut multipart: Multipart) -> Result<Vec<u8>, AppError> {
    while let Some(campo) = multipart
        .next_field()
        .await
        .map_err(|_| invalido("No se pudo leer el archivo enviado"))?
    {
        if campo.name() == Some("avatar") {
            let bytes = campo
                .bytes()
                .await
                .map_err(|_| invalido("No se pudo leer el archivo enviado"))?;
            if bytes.is_empty() {
                return Err(invalido("El archivo está vacío"));
            }
            return Ok(bytes.to_vec());
        }
    }
    Err(invalido("Falta la imagen (campo \"avatar\")"))
}

// Abre la imagen, la endereza (fotos de celular), la reduce y la guarda en JPG.
// Devuelve el nombre del archivo guardado.
pub async fn guardar_avatar(bytes: Vec<u8>, usuario_id: u64) -> Result<String, AppError> {
    let nombre = format!(
        "avatar_{usuario_id}_{}.jpg",
        chrono::Local::now().format("%Y%m%d%H%M%S%3f")
    );
    let ruta = carpeta_avatars().join(&nombre);

    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let imagen = abrir_imagen(&bytes)?;
        let imagen = imagen.thumbnail(LADO_MAXIMO, LADO_MAXIMO);
        // JPG no tiene transparencia: se pasa a RGB
        let imagen = DynamicImage::ImageRgb8(imagen.to_rgb8());

        std::fs::create_dir_all(carpeta_avatars()).map_err(error_interno)?;
        let mut archivo = std::fs::File::create(&ruta).map_err(error_interno)?;
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut archivo, 85);
        imagen.write_with_encoder(encoder).map_err(error_interno)
    })
    .await
    .map_err(error_interno)??;

    Ok(nombre)
}

fn abrir_imagen(bytes: &[u8]) -> Result<DynamicImage, AppError> {
    let no_imagen = || invalido("El archivo no es una imagen válida (jpg, png, webp o gif)");
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| no_imagen())?
        .into_decoder()
        .map_err(|_| no_imagen())?;
    let orientacion = decoder.orientation().ok();
    let mut imagen = DynamicImage::from_decoder(decoder).map_err(|_| no_imagen())?;
    if let Some(orientacion) = orientacion {
        imagen.apply_orientation(orientacion);
    }
    Ok(imagen)
}

// Borra la foto anterior (si no existe, no pasa nada)
pub fn borrar_avatar(nombre: Option<&str>) {
    if let Some(nombre) = nombre {
        // Evita rutas raras: solo el nombre del archivo
        if !nombre.contains(['/', '\\']) && !nombre.contains("..") {
            let _ = std::fs::remove_file(carpeta_avatars().join(nombre));
        }
    }
}

fn error_interno(e: impl std::fmt::Display) -> AppError {
    AppError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}
