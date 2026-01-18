use crate::{api::data::ApiConfig, config::Config};
use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use std::{ops::Deref, sync::Arc, thread};
use tower_http::cors::CorsLayer;

#[derive(Clone)]
struct AppState {
    config: Arc<Config>,
}

pub fn start_axum_in_thread(config: Config) -> thread::JoinHandle<()> {
    thread::spawn(|| {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        rt.block_on(async {
            let app = get_router(config);

            let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
                .await
                .expect("bind axum");

            axum::serve(listener, app).await.expect("serve axum");
        });
    })
}

fn get_router(config: Config) -> Router {
    let state = AppState {
        config: Arc::new(config),
    };

    Router::new()
        .route("/{format}/config", get(endpoint_json_config))
        .with_state(state)
        .layer(CorsLayer::permissive())
}

async fn endpoint_json_config(
    State(appstate): State<AppState>,
    Path(format): Path<String>,
) -> impl IntoResponse {
    let config: Config = appstate.config.deref().clone();
    let apiconfig: ApiConfig = config.into();

    match format.as_str() {
        "xml" => match apiconfig.get_text_xml() {
            Ok(body) => (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
                body,
            )
                .into_response(),
            Err(_err) => (StatusCode::INTERNAL_SERVER_ERROR, "decoding error").into_response(),
        },
        "json" => match apiconfig.get_text_json() {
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
