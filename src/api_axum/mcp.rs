use std::sync::Arc;

use crate::api::data::Station;
use crate::api_axum::AppState;
use crate::db::DbConnection;
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerInfo};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchStationsParams {
    /// Filter stations whose name contains this string (case-insensitive).
    pub name: Option<String>,
    /// If true, the name must match exactly.
    pub name_exact: Option<bool>,
    /// Filter by country name.
    pub country: Option<String>,
    /// Filter by ISO 3166-1 alpha-2 country code (e.g. "DE", "US").
    pub countrycode: Option<String>,
    /// Filter by state/region name.
    pub state: Option<String>,
    /// Filter by language name.
    pub language: Option<String>,
    /// Filter by a single tag (genre/category).
    pub tag: Option<String>,
    /// Comma-separated list of tags that must ALL be present.
    pub tag_list: Option<String>,
    /// Filter by audio codec (e.g. "MP3", "AAC").
    pub codec: Option<String>,
    /// Minimum bitrate in kbps (inclusive).
    pub bitrate_min: Option<u64>,
    /// Maximum bitrate in kbps (inclusive).
    pub bitrate_max: Option<u64>,
    /// Sort field: "name", "url", "homepage", "tags", "country", "state", "language",
    /// "votes", "codec", "bitrate", "lastcheckok", "clickcount", "clicktrend", "random".
    pub order: Option<String>,
    /// If true, reverse the sort order.
    pub reverse: Option<bool>,
    /// If true (default), hide stations that failed their last connectivity check.
    pub hidebroken: Option<bool>,
    /// Number of results to skip for pagination.
    pub offset: Option<u64>,
    /// Maximum number of results to return (default 100, max 1000).
    pub limit: Option<u64>,
}

#[derive(Clone)]
pub struct RadioBrowserMcp {
    tool_router: ToolRouter<Self>,
    state: AppState,
}

impl RadioBrowserMcp {
    pub fn new(state: AppState) -> Self {
        Self {
            tool_router: Self::tool_router(),
            state,
        }
    }
}

#[tool_router]
impl RadioBrowserMcp {
    #[tool(description = "Search radio stations in the Radio Browser database. \
        Returns a JSON array of matching station objects. Each station includes: \
        stationuuid, name, url, url_resolved, homepage, tags, country, countrycode, \
        state, language, codec, bitrate, votes, clickcount, clicktrend, lastcheckok.")]
    fn search_stations(
        &self,
        Parameters(params): Parameters<SearchStationsParams>,
    ) -> Result<String, String> {
        let db = &self.state.db_readonly;

        let tag_list: Vec<String> = params
            .tag_list
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();

        let order = params.order.clone().unwrap_or_else(|| "name".to_string());
        let limit = params.limit.unwrap_or(100).min(1000);

        let items = db
            .get_stations_advanced(
                params.name,
                params.name_exact.unwrap_or(false),
                params.country,
                false,
                params.countrycode,
                params.state,
                false,
                params.language,
                false,
                params.tag,
                false,
                tag_list,
                params.codec,
                params.bitrate_min.unwrap_or(0),
                params.bitrate_max.unwrap_or(1_000_000),
                None,
                None,
                None,
                None,
                None,
                None,
                &order,
                params.reverse.unwrap_or(false),
                params.hidebroken.unwrap_or(true),
                params.offset.unwrap_or(0),
                limit,
            )
            .map_err(|e| format!("Database error: {e}"))?;

        let stations: Vec<Station> = items.into_iter().map(Station::from).collect();
        serde_json::to_string(&stations).map_err(|e| format!("Serialization error: {e}"))
    }
}

#[tool_handler]
impl ServerHandler for RadioBrowserMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "radiobrowser",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(
                "Radio Browser MCP server. Use search_stations to find internet radio streams.",
            )
    }
}

pub fn create_mcp_service(
    state: AppState,
) -> StreamableHttpService<RadioBrowserMcp, LocalSessionManager> {
    StreamableHttpService::new(
        move || Ok(RadioBrowserMcp::new(state.clone())),
        Arc::new(LocalSessionManager::default()),
        Default::default(),
    )
}
