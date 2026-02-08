use crate::{api::cache::GenericCache, config::Config, db::MysqlConnection};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db_readonly: MysqlConnection,
    pub cache: GenericCache,
}
