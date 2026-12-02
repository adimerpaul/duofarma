// Productos con nombre parecido (para no crear duplicados al agregar uno nuevo).
// Tolera mayúsculas, acentos, espacios dobles y errores de tipeo ("paracetmol").
use super::producto::{Producto, select_productos};
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize)]
pub struct Parecido {
    #[serde(flatten)]
    pub producto: Producto,
    pub parecido: u8, // 0..100
}

const MAX_PALABRAS: usize = 6;
const MAX_CANDIDATOS: i64 = 400;
const MINIMO: f64 = 0.55; // por debajo no se considera parecido

// Minúsculas, sin acentos, solo letras y números
fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            c if c.is_alphanumeric() => c.to_ascii_lowercase(),
            _ => ' ',
        })
        .collect()
}

fn palabras(texto: &str) -> Vec<String> {
    normalizar(texto)
        .split_whitespace()
        // Se ignoran palabras de relleno muy comunes en farmacia
        .filter(|p| {
            !matches!(
                *p,
                "x" | "de" | "la" | "el" | "con" | "en" | "y" | "mg" | "ml" | "g" | "gr"
            )
        })
        .map(str::to_string)
        .collect()
}

// Distancia de edición (cuántas letras hay que cambiar)
fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previa: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut actual = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let costo = usize::from(ca != *cb);
            actual.push(
                (previa[j] + costo)
                    .min(previa[j + 1] + 1)
                    .min(actual[j] + 1),
            );
        }
        previa = actual;
    }
    previa[b.len()]
}

fn similitud(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    // Prefijo: "parace" es parte de "paracetamol"
    if a.len() >= 4 && b.starts_with(a) || b.len() >= 4 && a.starts_with(b) {
        return 0.9;
    }
    let largo = a.chars().count().max(b.chars().count());
    1.0 - levenshtein(a, b) as f64 / largo as f64
}

// Promedio de la mejor coincidencia de cada palabra buscada (+ un poco si
// la primera palabra coincide, que suele ser la marca o el principio activo)
fn puntaje(buscadas: &[String], nombre: &str) -> f64 {
    let del_producto = palabras(nombre);
    if del_producto.is_empty() {
        return 0.0;
    }
    let mejores: Vec<f64> = buscadas
        .iter()
        .map(|b| {
            del_producto
                .iter()
                .map(|p| similitud(b, p))
                .fold(0.0, f64::max)
        })
        .collect();
    let promedio = mejores.iter().sum::<f64>() / mejores.len() as f64;
    let primera = similitud(&buscadas[0], &del_producto[0]);
    (promedio * 0.8 + primera * 0.2).min(1.0)
}

pub async fn buscar(db: &MySqlPool, nombre: &str) -> Result<Vec<Parecido>, sqlx::Error> {
    let buscadas: Vec<String> = palabras(nombre).into_iter().take(MAX_PALABRAS).collect();
    if buscadas.is_empty() {
        return Ok(Vec::new());
    }

    // Candidatos: nombres que contienen el comienzo de alguna palabra
    // (4 letras alcanzan para encontrar errores de tipeo al final)
    let patrones: Vec<String> = buscadas
        .iter()
        .map(|p| format!("%{}%", p.chars().take(4).collect::<String>()))
        .collect();
    let condicion = vec!["p.nombre LIKE ?"; patrones.len()].join(" OR ");
    let sql = format!(
        "{} WHERE p.deleted_at IS NULL AND ({condicion}) LIMIT {MAX_CANDIDATOS}",
        select_productos(None)
    );
    let mut q = sqlx::query_as::<_, Producto>(&sql);
    for p in &patrones {
        q = q.bind(p);
    }
    let candidatos = q.fetch_all(db).await?;

    let mut parecidos: Vec<Parecido> = candidatos
        .into_iter()
        .filter_map(|producto| {
            let s = puntaje(&buscadas, &producto.nombre);
            (s >= MINIMO).then(|| Parecido {
                parecido: (s * 100.0).round() as u8,
                producto,
            })
        })
        .collect();
    parecidos.sort_by(|a, b| {
        b.parecido
            .cmp(&a.parecido)
            .then(a.producto.nombre.cmp(&b.producto.nombre))
    });
    parecidos.truncate(8);
    Ok(parecidos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tolera_tipeo_acentos_y_espacios() {
        let b = palabras("paracetmol 500");
        assert!(puntaje(&b, "PARACETAMOL 500 MG X COMP.") > 0.8);
        assert!(puntaje(&palabras("solucion"), "SOLUCIÒN FISIOLOGICA") > 0.9);
        assert!(puntaje(&palabras("omeprazol 20"), "OMEPRAZOL 20  MG") > 0.9);
        assert!(puntaje(&palabras("paracetamol"), "NITROFURANTOINA 100 MG") < MINIMO);
    }
}
