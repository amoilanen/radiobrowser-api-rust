mod appstate;
mod cache;
mod config;
mod countries;
mod countrycodes;
mod logs;
mod metrics;
mod paramtype;
mod stats;

use crate::api_axum::countries::{endpoint_post_countries, endpoint_post_countries_filtered};
use crate::api_axum::countrycodes::{
    endpoint_get_countrycodes, endpoint_get_countrycodes_filtered, endpoint_post_countrycodes,
    endpoint_post_countrycodes_filtered,
};
use crate::{api::cache::GenericCache, api_axum::countries::endpoint_get_countries_filtered};
use crate::{config::Config, db::MysqlConnection, prometheus_exporter::RegistryLinks};
pub use appstate::AppState;
use axum::{
    Router,
    middleware::{self},
    routing::{get, post},
};
use cache::cache_layer;
use config::endpoint_get_config;
use countries::endpoint_get_countries;
use logs::access_log;
use metrics::endpoint_get_metrics;
use stats::endpoint_get_stats;
use std::{net::SocketAddr, time::Duration};
use std::{sync::Arc, thread};
use tower_http::cors::CorsLayer;

pub fn start_axum_in_thread(
    connection_readonly: MysqlConnection,
    config: Config,
    registry: RegistryLinks,
    cache: GenericCache,
) -> thread::JoinHandle<()> {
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
            registry,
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
    let uncached = Router::new()
        .route("/metrics", get(endpoint_get_metrics))
        .with_state(appstate.clone())
        .layer(CorsLayer::permissive())
        .layer(middleware::from_fn_with_state(appstate.clone(), access_log));

    let cached = Router::new()
        .route("/{format}/config", get(endpoint_get_config))
        .route("/{format}/stats", get(endpoint_get_stats))
        .route("/{format}/countries", get(endpoint_get_countries))
        .route(
            "/{format}/countries/{filter}",
            get(endpoint_get_countries_filtered),
        )
        .route("/{format}/countries", post(endpoint_post_countries))
        .route(
            "/{format}/countries/{filter}",
            post(endpoint_post_countries_filtered),
        )
        .route("/{format}/countrycodes", get(endpoint_get_countrycodes))
        .route(
            "/{format}/countrycodes/{filter}",
            get(endpoint_get_countrycodes_filtered),
        )
        .route("/{format}/countrycodes", post(endpoint_post_countrycodes))
        .route(
            "/{format}/countrycodes/{filter}",
            post(endpoint_post_countrycodes_filtered),
        )
        .with_state(appstate.clone())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn_with_state(
            appstate.clone(),
            cache_layer,
        ))
        .layer(middleware::from_fn_with_state(appstate.clone(), access_log));

    Router::new().merge(uncached).merge(cached)
}
