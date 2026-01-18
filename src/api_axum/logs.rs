use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Request, header},
    middleware::Next,
    response::Response,
};
use std::{net::SocketAddr, time::Instant};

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

    res
}
