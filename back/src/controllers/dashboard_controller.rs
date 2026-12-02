use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::dashboard::{self, Filtro};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use chrono::{Datelike, Duration, Local, NaiveDate};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

// Más de estos días -> el gráfico se agrupa por mes
const DIAS_MAXIMOS_POR_DIA: i64 = 62;

#[derive(Deserialize)]
pub struct DashboardQuery {
    // Rango de los gráficos y listas (por defecto: hoy)
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    // Vacío o 0 = todas (solo con "Todas las Sucursales"; si no, la propia)
    sucursal_id: Option<u64>,
    // Vacío o 0 = todos los vendedores
    usuario_id: Option<u64>,
}

// GET /api/dashboard?desde=2026-01-01&hasta=2026-11-29&sucursal_id=1&usuario_id=3
// -> ventas de hoy, ayer, esta semana, este mes y este año, y el detalle del rango.
// Un solo día se muestra por horas (comparado con el día anterior).
// La ganancia solo se envía a quien tiene "Ver Ganancias".
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<DashboardQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Dashboard").await?;
    let ganancia = yo.exigir(&db, "Ver Ganancias").await.is_ok();
    let todas = yo.todas_las_sucursales(&db).await?;

    // Sin sucursal: todas si tiene el permiso; si no, la suya
    let sucursal_id = match q.sucursal_id.filter(|&s| s > 0) {
        None if todas => None,
        pedida => Some(yo.sucursal(&db, pedida).await?),
    };
    let f = Filtro {
        sucursal_id,
        usuario_id: q.usuario_id.filter(|&u| u > 0),
    };

    let hoy = Local::now().date_naive();
    let ayer = hoy - Duration::days(1);
    let inicio_semana = hoy - Duration::days(hoy.weekday().num_days_from_monday() as i64);
    let inicio_mes = hoy.with_day(1).unwrap_or(hoy);
    let inicio_anio = hoy.with_ordinal(1).unwrap_or(hoy);

    // Rango elegido (si viene al revés, se acomoda)
    let mut desde = q.desde.unwrap_or(hoy);
    let mut hasta = q.hasta.unwrap_or(desde.max(hoy));
    if desde > hasta {
        std::mem::swap(&mut desde, &mut hasta);
    }
    if (hasta - desde).num_days() > 366 * 5 {
        return Err(AppError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "El rango de fechas no puede pasar de 5 años",
        ));
    }

    let dias = (hasta - desde).num_days();
    let (agrupado, grafico) = if dias == 0 {
        ("hora", dashboard::por_hora(&db, desde, f, ganancia).await?)
    } else if dias > DIAS_MAXIMOS_POR_DIA {
        (
            "mes",
            dashboard::por_mes(&db, desde, hasta, f, ganancia).await?,
        )
    } else {
        (
            "dia",
            dashboard::por_dia(&db, desde, hasta, f, ganancia).await?,
        )
    };

    // Rango anterior del mismo largo (para comparar: "+12% vs. período anterior")
    let largo = Duration::days(dias + 1);
    let anterior = dashboard::resumen(&db, desde - largo, hasta - largo, f, ganancia).await?;

    Ok(Json(json!({
        "ver_ganancias": ganancia,
        "todas_las_sucursales": todas,
        "filtro": { "sucursal_id": f.sucursal_id, "usuario_id": f.usuario_id },
        // Opciones de los filtros
        "vendedores": dashboard::vendedores(&db, f.sucursal_id).await?,
        "periodos": {
            "hoy": dashboard::resumen(&db, hoy, hoy, f, ganancia).await?,
            "ayer": dashboard::resumen(&db, ayer, ayer, f, ganancia).await?,
            "semana": dashboard::resumen(&db, inicio_semana, hoy, f, ganancia).await?,
            "mes": dashboard::resumen(&db, inicio_mes, hoy, f, ganancia).await?,
            "anio": dashboard::resumen(&db, inicio_anio, hoy, f, ganancia).await?,
        },
        // Fechas de cada período, para que el front pueda elegirlos
        "fechas": {
            "hoy": [hoy, hoy],
            "ayer": [ayer, ayer],
            "semana": [inicio_semana, hoy],
            "mes": [inicio_mes, hoy],
            "anio": [inicio_anio, hoy],
        },
        // Todo lo siguiente es del rango elegido
        "rango": {
            "desde": desde,
            "hasta": hasta,
            "agrupado": agrupado,
            "resumen": dashboard::resumen(&db, desde, hasta, f, ganancia).await?,
            "anterior": anterior,
        },
        "grafico": grafico,
        "pagos": dashboard::pagos(&db, desde, hasta, f).await?,
        "productos_top": dashboard::productos_top(&db, desde, hasta, f).await?,
        "usuarios": dashboard::por_usuario(&db, desde, hasta, f).await?,
    })))
}
