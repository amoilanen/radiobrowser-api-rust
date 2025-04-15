use serde::{Serialize,Deserialize};

#[derive(PartialEq, Serialize, Deserialize, Debug)]
pub struct StationExport {
    pub stationuuid: String,
    pub name: String,
    pub url_stream: String,
    pub url_homepage: String,
    pub url_favicon: String,
    pub tags: String,
    pub iso_3166_1: String,
    pub iso_3166_2: Option<String>,
    pub iso_639: Option<String>,
    pub geo_lat: Option<f64>,
    pub geo_long: Option<f64>,
}
