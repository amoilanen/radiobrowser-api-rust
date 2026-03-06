use axum::{
    body::Body,
    extract::{ConnectInfo, State},
    http::{HeaderMap, Request, header},
    middleware::Next,
    response::Response,
};
use std::{net::SocketAddr, time::Instant};

use crate::api_axum::AppState;

fn header_str(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn clean_url(original_url: &str) -> Option<&str> {
    let url_without_query: Vec<&str> = original_url.split("?").collect();
    if url_without_query.len() > 0 {
        let matches = url_without_query[0].matches("/");
        let filtered = match matches.count() {
            4 => url_without_query[0].rsplitn(2, "/").collect::<Vec<&str>>()[1],
            3 => {
                if url_without_query[0].contains("/stations/") {
                    url_without_query[0]
                } else {
                    url_without_query[0].rsplitn(2, "/").collect::<Vec<&str>>()[1]
                }
            }
            _ => url_without_query[0],
        };
        Some(filtered)
    } else {
        None
    }
}

pub async fn access_log(State(state): State<AppState>, req: Request<Body>, next: Next) -> Response {
    let registry = state.registry;
    let timer = registry
        .timer
        .with_label_values(&[req.method()])
        .start_timer();

    let url = req.uri().to_string();
    let cleaned_url = clean_url(&url);

    let start = Instant::now();

    let method = req.method().clone();
    let path = req.uri().path().to_owned();

    let h = req.headers();
    let referer = header_str(h, header::REFERER).unwrap_or("-").to_string();
    let ua = header_str(h, header::USER_AGENT).unwrap_or("-").to_string();
    let content_type = header_str(h, header::CONTENT_TYPE)
        .map(|v| v.split(';').next().unwrap_or(v).trim().to_string())
        .unwrap_or_else(|| "none".to_string());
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

    use time::{OffsetDateTime, format_description::FormatItem, macros::format_description};
    static APACHE_TIME_FMT: &[FormatItem<'static>] =
        format_description!("[day]/[month]/[year]:[hour]:[minute]:[second].[subsecond digits:6]");
    let now = OffsetDateTime::now_utc();
    let ts = now
        .format(&APACHE_TIME_FMT)
        .unwrap_or_else(|_| "-".to_string());

    println!(
        "AXUM {} {} - [{}] \"{} {}\" {} 0 \"{}\" \"{}\"",
        remote_ip, secs, ts, method, path, status, referer, ua
    );

    match cleaned_url {
        Some(cleaned_url) => {
            registry
                .api_calls
                .with_label_values(&[method.as_str(), cleaned_url, &res.status().as_str()])
                .inc();
        }
        None => {}
    };
    registry
        .content_type_requests
        .with_label_values(&[method.as_str(), &content_type])
        .inc();

    timer.observe_duration();

    res
}
