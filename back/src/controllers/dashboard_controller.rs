use crate::auth::UsuarioAuth;
use crate::errors::AppError;
use crate::models::dashboard;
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
    // Rango de los gráficos y listas (por defecto: este mes)
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
}

// GET /api/dashboard?desde=2026-01-01&hasta=2026-11-29
// -> ventas de hoy, ayer, esta semana, este mes y este año, y el detalle del rango.
// La ganancia solo se envía a quien tiene "Ver Ganancias".
pub async fn index(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    Query(q): Query<DashboardQuery>,
) -> Result<impl IntoResponse, AppError> {
    yo.exigir(&db, "Ver Ventas").await?;
    let ganancia = yo.exigir(&db, "Ver Ganancias").await.is_ok();

    let hoy = Local::now().date_naive();
    let ayer = hoy - Duration::days(1);
    let inicio_semana = hoy - Duration::days(hoy.weekday().num_days_from_monday() as i64);
    let inicio_mes = hoy.with_day(1).unwrap_or(hoy);
    let inicio_anio = hoy.with_ordinal(1).unwrap_or(hoy);

    // Rango elegido (si viene al revés, se acomoda)
    let mut desde = q.desde.unwrap_or(inicio_mes);
    let mut hasta = q.hasta.unwrap_or(hoy);
    if desde > hasta {
        std::mem::swap(&mut desde, &mut hasta);
    }
    if (hasta - desde).num_days() > 366 * 5 {
        return Err(AppError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "El rango de fechas no puede pasar de 5 años",
        ));
    }

    let por_mes = (hasta - desde).num_days() > DIAS_MAXIMOS_POR_DIA;
    let grafico = if por_mes {
        dashboard::por_mes(&db, desde, hasta, ganancia).await?
    } else {
        dashboard::por_dia(&db, desde, hasta, ganancia).await?
    };

    Ok(Json(json!({
        "ver_ganancias": ganancia,
        "periodos": {
            "hoy": dashboard::resumen(&db, hoy, hoy, ganancia).await?,
            "ayer": dashboard::resumen(&db, ayer, ayer, ganancia).await?,
            "semana": dashboard::resumen(&db, inicio_semana, hoy, ganancia).await?,
            "mes": dashboard::resumen(&db, inicio_mes, hoy, ganancia).await?,
            "anio": dashboard::resumen(&db, inicio_anio, hoy, ganancia).await?,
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
            "agrupado": if por_mes { "mes" } else { "dia" },
            "resumen": dashboard::resumen(&db, desde, hasta, ganancia).await?,
        },
        "diario": grafico,
        "pagos": dashboard::pagos(&db, desde, hasta).await?,
        "productos_top": dashboard::productos_top(&db, desde, hasta).await?,
        "usuarios": dashboard::por_usuario(&db, desde, hasta).await?,
    })))
}
