mod appstate;
mod config;
mod logs;
mod stats;
mod cache;

use crate::{api_axum::stats::endpoint_get_stats, config::Config, db::MysqlConnection};
pub use appstate::AppState;
use axum::{
    Router,
    middleware::{self},
    routing::get,
};
use config::endpoint_get_config;
use logs::access_log;
use std::{net::SocketAddr, time::Duration};
use std::{sync::Arc, thread};
use tower_http::cors::CorsLayer;
use crate::api::cache::GenericCache;
use cache::cache_layer;

pub fn start_axum_in_thread(
    connection_readonly: MysqlConnection,
    config: Config,
) -> thread::JoinHandle<()> {
    let cache = GenericCache::new(
        config.cache_type.clone().into(),
        config.cache_url.clone(),
        config
            .cache_ttl
            .as_secs()
            .try_into()
            .expect("cache-ttl is too high"),
    );

    if cache.needs_cleanup() {
        let mut cache_cleanup = cache.clone();
        thread::spawn(move || {
            loop {
                trace!("Cache cleanup run..");
                cache_cleanup.cleanup();
                thread::sleep(Duration::from_secs(60));
            }
        });
    }

    thread::spawn(|| {
        let bind_addr = format!("{}:{}", config.listen_host, config.listen_port + 1);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        let state = AppState {
            config: Arc::new(config),
            db_readonly: connection_readonly,
            cache,
        };

        rt.block_on(async {
            let app = get_router(state);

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

fn get_router(appstate: AppState) -> Router {
    Router::new()
        .route("/{format}/config", get(endpoint_get_config))
        .route("/{format}/stats", get(endpoint_get_stats))
        .with_state(appstate.clone())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn_with_state(appstate.clone(), cache_layer))
        .layer(middleware::from_fn(access_log))
}
