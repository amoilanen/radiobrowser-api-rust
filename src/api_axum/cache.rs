use super::AppState;
use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

#[derive(serde::Serialize, serde::Deserialize)]
struct CachedResponse {
    content_type: String,
    body: String,
}

// Cache middleware
pub async fn cache_layer(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let cache_key = format!("cache:{}", req.uri().path());

    // Try to get from cache
    if let Some(cached) = state.cache.get(&cache_key) {
        if let Ok(entry) = serde_json::from_str::<CachedResponse>(&cached) {
            info!("return cached");
            state.registry.cache_hits.inc();
            return (
                StatusCode::OK,
                [(axum::http::header::CONTENT_TYPE, entry.content_type)],
                entry.body,
            )
                .into_response();
        }
    }

    // Get response from handler
    let response = next.run(req).await;

    // Extract response body for caching
    let (parts, body) = response.into_parts();
    let content_type = parts
        .headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(b) => b,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };

    // Cache successful responses
    if parts.status == StatusCode::OK {
        if let Ok(body_str) = String::from_utf8(bytes.to_vec()) {
            let entry = CachedResponse {
                content_type: content_type.to_string(),
                body: body_str,
            };
            if let Ok(json) = serde_json::to_string(&entry) {
                state.cache.set(&cache_key, &json);
            }
        }
    }
    info!("return refreshed: {}", content_type);
    state.registry.cache_misses.inc();

    // Reconstruct response
    Response::from_parts(parts, Body::from(bytes))
}
