use super::AppState;
use crate::config::Config;
use axum::http::{StatusCode, header};
use axum::{extract::State, response::IntoResponse};
use std::ops::Deref;

pub async fn endpoint_get_metrics(State(appstate): State<AppState>) -> impl IntoResponse {
    let connection_readonly = appstate.db_readonly;
    let config: Config = appstate.config.deref().clone();
    let result = crate::prometheus_exporter::render_internal(
        &connection_readonly,
        config.broken_stations_never_working_timeout.as_secs(),
        config.broken_stations_timeout.as_secs(),
        appstate.registry,
    );
    match result {
        Ok(body) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            body,
        )
            .into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR,).into_response(),
    }
}
