mod appstate;
mod config;
mod logs;

use crate::config::Config;
pub use appstate::AppState;
use axum::{
    Router,
    middleware::{self},
    routing::get,
};
use config::endpoint_get_config;
use logs::access_log;
use std::net::SocketAddr;
use std::{sync::Arc, thread};
use tower_http::cors::CorsLayer;

pub fn start_axum_in_thread(config: Config) -> thread::JoinHandle<()> {
    thread::spawn(|| {
        let bind_addr = format!("{}:{}", config.listen_host, config.listen_port + 1);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        rt.block_on(async {
            let app = get_router(config);

            let listener = tokio::net::TcpListener::bind(bind_addr)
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

fn get_router(config: Config) -> Router {
    let state = AppState {
        config: Arc::new(config),
    };

    Router::new()
        .route("/{format}/config", get(endpoint_get_config))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(middleware::from_fn(access_log))
}
