use super::AppState;
use crate::DbConnection;
use crate::api::data::Status;
use crate::db::MysqlConnection;
use anyhow::Result;
use axum::{
    extract::{Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
};

fn get_status(connection_readonly: MysqlConnection) -> Result<Status> {
    let version = env!("CARGO_PKG_VERSION");
    let status = Status::new(
        1,
        Some(version.to_string()),
        "OK".to_string(),
        connection_readonly.get_station_count_working()?,
        connection_readonly.get_station_count_broken()?,
        connection_readonly.get_tag_count()?,
        connection_readonly.get_click_count_last_hour()?,
        connection_readonly.get_click_count_last_day()?,
        connection_readonly.get_language_count()?,
        connection_readonly.get_country_count()?,
    );
    Ok(status)
}

pub async fn endpoint_get_stats(
    State(appstate): State<AppState>,
    Path(format): Path<String>,
) -> impl IntoResponse {
    let connection_readonly = appstate.db_readonly;

    let status = match get_status(connection_readonly) {
        Ok(status) => status,
        Err(_err) => {
            return (StatusCode::INTERNAL_SERVER_ERROR,).into_response();
        }
    };

    match format.as_str() {
        "xml" => match status.get_text_xml() {
            Ok(body) => (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
                body,
            )
                .into_response(),
            Err(_err) => (StatusCode::INTERNAL_SERVER_ERROR, "decoding error").into_response(),
        },
        "json" => match status.get_text_json() {
            Ok(body) => (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
                body,
            )
                .into_response(),
            Err(_err) => (StatusCode::INTERNAL_SERVER_ERROR, "decoding error").into_response(),
        },
        _ => (StatusCode::NOT_ACCEPTABLE,).into_response(),
    }
}
