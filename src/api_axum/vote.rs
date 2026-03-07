use super::AppState;
use crate::api::data::ResultMessage;
use crate::db::DbConnection;
use crate::db::DbConnectionWrite;
use axum::{
    body::Body,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, Response, StatusCode, header},
    response::IntoResponse,
};
use std::net::SocketAddr;

pub async fn endpoint_vote(
    State(appstate): State<AppState>,
    Path((format, uuid)): Path<(String, String)>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response<Body> {
    let remote_ip = headers
        .get(header::FORWARDED)
        .and_then(|v| v.to_str().ok())
        .unwrap_or(&addr.ip().to_string())
        .to_string();

    let station = appstate
        .db_readonly
        .get_station_by_uuid(&uuid)
        .ok()
        .and_then(|mut list| if list.is_empty() { None } else { Some(list.remove(0)) });

    let result = appstate.db_readwrite.vote_for_station(&remote_ip, station);

    match format.as_str() {
        "json" => {
            let msg = match result {
                Ok(message) => ResultMessage::new(true, message),
                Err(err) => ResultMessage::new(false, err.to_string()),
            };
            match serde_json::to_string(&msg) {
                Ok(body) => (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
                    body,
                )
                    .into_response(),
                Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "encoding error").into_response(),
            }
        }
        "xml" => {
            let msg = match result {
                Ok(message) => ResultMessage::new(true, message),
                Err(err) => ResultMessage::new(false, err.to_string()),
            };
            match msg.serialize_xml() {
                Ok(body) => (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
                    body,
                )
                    .into_response(),
                Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "encoding error").into_response(),
            }
        }
        _ => (StatusCode::NOT_ACCEPTABLE,).into_response(),
    }
}
