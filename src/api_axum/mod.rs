use crate::{api::data::ApiConfig, config::Config};
use axum::{
    Router,
    body::Body,
    extract::{ConnectInfo, Path, State},
    http::{HeaderMap, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use std::{net::SocketAddr, time::Instant};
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

            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .expect("serve axum");
        });
    })
}

fn header_str(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

pub async fn access_log(req: Request<Body>, next: Next) -> Response {
    let start = Instant::now();

    let method = req.method().clone();
    let path = req.uri().path().to_owned();

    let h = req.headers();
    let referer = header_str(h, header::REFERER).unwrap_or("-").to_string();
    let ua = header_str(h, header::USER_AGENT).unwrap_or("-").to_string();
    let remote_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "-".to_string());
    let remote_ip = header_str(h, header::FORWARDED)
        .unwrap_or(&remote_ip)
        .to_string();

    let res = next.run(req).await;

    let status = res.status().as_u16();
    let secs = start.elapsed().as_secs_f64();

    use time::{format_description::FormatItem, macros::format_description, OffsetDateTime};
    static APACHE_TIME_FMT: &[FormatItem<'static>] = format_description!(
        "[day]/[month]/[year]:[hour]:[minute]:[second].[subsecond digits:6]"
    );
    let now = OffsetDateTime::now_utc();
    let ts = now
        .format(&APACHE_TIME_FMT)
        .unwrap_or_else(|_| "-".to_string());

    println!(
        "{} {} - [{}] \"{} {}\" {} 0 \"{}\" \"{}\"",
        remote_ip, secs, ts, method, path, status, referer, ua
    );

    res
}

fn get_router(config: Config) -> Router {
    let state = AppState {
        config: Arc::new(config),
    };

    Router::new()
        .route("/{format}/config", get(endpoint_json_config))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(middleware::from_fn(access_log))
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
