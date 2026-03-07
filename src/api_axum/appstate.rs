use crate::{
    api::cache::GenericCache, config::Config, db::MysqlConnection,
    prometheus_exporter::RegistryLinks,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db_readonly: MysqlConnection,
    pub db_readwrite: MysqlConnection,
    pub cache: GenericCache,
    pub registry: RegistryLinks,
}
