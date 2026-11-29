use crate::archivos::carpeta_uploads;
use crate::errors::AppError;
use axum::extract::Multipart;
use axum::http::StatusCode;
use image::{DynamicImage, ImageDecoder, ImageReader};
use std::io::Cursor;
use std::path::PathBuf;

// Las fotos de productos se guardan como máximo de 600x600 px
const LADO_MAXIMO: u32 = 600;
// Calidad WebP (0-100)
const CALIDAD_WEBP: f32 = 80.0;

// uploads/productos (se sirve en /img/productos)
pub fn carpeta() -> PathBuf {
    carpeta_uploads().join("productos")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

fn error_interno(e: impl std::fmt::Display) -> AppError {
    AppError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

// Lee el campo "imagen" de un formulario multipart
pub async fn leer(mut multipart: Multipart) -> Result<Vec<u8>, AppError> {
    let error = || invalido("No se pudo leer el archivo enviado");
    while let Some(campo) = multipart.next_field().await.map_err(|_| error())? {
        if campo.name() == Some("imagen") {
            let bytes = campo.bytes().await.map_err(|_| error())?;
            if bytes.is_empty() {
                return Err(invalido("El archivo está vacío"));
            }
            return Ok(bytes.to_vec());
        }
    }
    Err(invalido("Falta la imagen (campo \"imagen\")"))
}

// Endereza, reduce y guarda en WebP (con pérdida, pesa mucho menos que JPG). Devuelve el nombre del archivo.
pub async fn guardar(bytes: Vec<u8>, producto_id: u64) -> Result<String, AppError> {
    let nombre = format!(
        "producto_{producto_id}_{}.webp",
        chrono::Local::now().format("%Y%m%d%H%M%S%3f")
    );
    let ruta = carpeta().join(&nombre);

    tokio::task::spawn_blocking(move || -> Result<(), AppError> {
        let no_imagen = || invalido("El archivo no es una imagen válida (jpg, png, webp o gif)");
        let mut decoder = ImageReader::new(Cursor::new(&bytes))
            .with_guessed_format()
            .map_err(|_| no_imagen())?
            .into_decoder()
            .map_err(|_| no_imagen())?;
        let orientacion = decoder.orientation().ok();
        let mut imagen = DynamicImage::from_decoder(decoder).map_err(|_| no_imagen())?;
        if let Some(o) = orientacion {
            imagen.apply_orientation(o);
        }
        let imagen = imagen.thumbnail(LADO_MAXIMO, LADO_MAXIMO);
        let rgba = imagen.to_rgba8();
        let webp =
            webp::Encoder::from_rgba(&rgba, rgba.width(), rgba.height()).encode(CALIDAD_WEBP);

        std::fs::create_dir_all(carpeta()).map_err(error_interno)?;
        std::fs::write(&ruta, &*webp).map_err(error_interno)
    })
    .await
    .map_err(error_interno)??;

    Ok(nombre)
}

// Borra la foto anterior (si no existe, no pasa nada)
pub fn borrar(nombre: Option<&str>) {
    if let Some(nombre) = nombre
        && !nombre.contains(['/', '\\'])
        && !nombre.contains("..")
    {
        let _ = std::fs::remove_file(carpeta().join(nombre));
    }
}
