use serde_json::json;

pub fn generate_openapi_spec(server_url: &str, version: &str) -> serde_json::Value {
    json!({
        "openapi": "3.0.0",
        "info": {
            "title": "Radio Browser API",
            "version": version,
            "description": "API for radio browser service - allows searching and adding radio stations",
            "license": {
                "name": "AGPL-3.0",
                "url": "https://www.gnu.org/licenses/agpl-3.0.html"
            },
            "contact": {
                "name": "Radio Browser",
                "url": "https://www.radio-browser.info"
            }
        },
        "servers": [
            {
                "url": server_url,
                "description": "Radio Browser API Server"
            }
        ],
        "paths": {
            "/json/stations": {
                "get": {
                    "summary": "Get all stations",
                    "description": "Returns a list of all radio stations",
                    "tags": ["stations"],
                    "parameters": [
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "offset",
                            "in": "query",
                            "description": "Offset for pagination",
                            "schema": {"type": "integer", "default": 0}
                        },
                        {
                            "name": "limit",
                            "in": "query",
                            "description": "Limit of results",
                            "schema": {"type": "integer", "default": 100}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Station"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/stations/byuuid/{uuid}": {
                "get": {
                    "summary": "Get station by UUID",
                    "description": "Returns a station by its UUID",
                    "tags": ["stations"],
                    "parameters": [
                        {
                            "name": "uuid",
                            "in": "path",
                            "required": true,
                            "description": "Station UUID",
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Station"}
                                }
                            }
                        },
                        "404": {
                            "description": "Station not found"
                        }
                    }
                }
            },
            "/json/stations/search": {
                "get": {
                    "summary": "Search stations",
                    "description": "Search for stations with advanced filters",
                    "tags": ["stations"],
                    "parameters": [
                        {
                            "name": "name",
                            "in": "query",
                            "description": "Name of the station to search for",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "nameExact",
                            "in": "query",
                            "description": "Only exact matches for name",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "country",
                            "in": "query",
                            "description": "Country to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "countryExact",
                            "in": "query",
                            "description": "Only exact matches for country",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "countrycode",
                            "in": "query",
                            "description": "Country code to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "state",
                            "in": "query",
                            "description": "State to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "language",
                            "in": "query",
                            "description": "Language to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "tag",
                            "in": "query",
                            "description": "Tag to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "tagList",
                            "in": "query",
                            "description": "Comma-separated list of tags",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "codec",
                            "in": "query",
                            "description": "Codec to filter by",
                            "schema": {"type": "string"}
                        },
                        {
                            "name": "bitrateMin",
                            "in": "query",
                            "description": "Minimum bitrate",
                            "schema": {"type": "integer", "default": 0}
                        },
                        {
                            "name": "bitrateMax",
                            "in": "query",
                            "description": "Maximum bitrate",
                            "schema": {"type": "integer", "default": 1000000}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Station"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/countries": {
                "get": {
                    "summary": "Get all countries",
                    "description": "Returns a list of all countries with radio stations",
                    "tags": ["countries"],
                    "parameters": [
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Country"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/tags": {
                "get": {
                    "summary": "Get all tags",
                    "description": "Returns a list of all tags",
                    "tags": ["tags"],
                    "parameters": [
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Tag"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/languages": {
                "get": {
                    "summary": "Get all languages",
                    "description": "Returns a list of all languages",
                    "tags": ["languages"],
                    "parameters": [
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Language"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/codecs": {
                "get": {
                    "summary": "Get all codecs",
                    "description": "Returns a list of all codecs",
                    "tags": ["codecs"],
                    "parameters": [
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/Codec"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/states": {
                "get": {
                    "summary": "Get all states",
                    "description": "Returns a list of all states",
                    "tags": ["states"],
                    "parameters": [
                        {
                            "name": "order",
                            "in": "query",
                            "description": "Order results by",
                            "schema": {"type": "string", "default": "name"}
                        },
                        {
                            "name": "reverse",
                            "in": "query",
                            "description": "Reverse the result order",
                            "schema": {"type": "boolean", "default": false}
                        },
                        {
                            "name": "hidebroken",
                            "in": "query",
                            "description": "Hide broken stations",
                            "schema": {"type": "boolean", "default": false}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "array",
                                        "items": {"$ref": "#/components/schemas/State"}
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/json/stats": {
                "get": {
                    "summary": "Get API stats",
                    "description": "Returns statistics about the Radio Browser database",
                    "tags": ["stats"],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Status"}
                                }
                            }
                        }
                    }
                }
            },
            "/json/vote/{uuid}": {
                "get": {
                    "summary": "Vote for a station",
                    "description": "Vote for a station by its UUID",
                    "tags": ["stations"],
                    "parameters": [
                        {
                            "name": "uuid",
                            "in": "path",
                            "required": true,
                            "description": "Station UUID",
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful vote",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/ResultMessage"}
                                }
                            }
                        },
                        "404": {
                            "description": "Station not found"
                        }
                    }
                }
            },
            "/json/url/{uuid}": {
                "get": {
                    "summary": "Get station stream URL",
                    "description": "Retrieve a station's stream URL by its UUID and count as a click",
                    "tags": ["stations"],
                    "parameters": [
                        {
                            "name": "uuid",
                            "in": "path",
                            "required": true,
                            "description": "Station UUID",
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Successful response",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/Station"}
                                }
                            }
                        },
                        "404": {
                            "description": "Station not found"
                        }
                    }
                }
            },
            "/json/add": {
                "post": {
                    "summary": "Add a new station",
                    "description": "Add a new radio station to the database",
                    "tags": ["stations"],
                    "requestBody": {
                        "description": "Station details",
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["name", "url"],
                                    "properties": {
                                        "name": {
                                            "type": "string",
                                            "description": "Name of the station"
                                        },
                                        "url": {
                                            "type": "string",
                                            "description": "URL of the station stream"
                                        },
                                        "homepage": {
                                            "type": "string",
                                            "description": "Homepage of the station"
                                        },
                                        "favicon": {
                                            "type": "string",
                                            "description": "URL of the station favicon"
                                        },
                                        "country": {
                                            "type": "string",
                                            "description": "Country of the station"
                                        },
                                        "countrycode": {
                                            "type": "string",
                                            "description": "Country code of the station"
                                        },
                                        "state": {
                                            "type": "string",
                                            "description": "State of the station"
                                        },
                                        "language": {
                                            "type": "string",
                                            "description": "Language of the station"
                                        },
                                        "tags": {
                                            "type": "string",
                                            "description": "Tags of the station (comma separated)"
                                        }
                                    }
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Station added successfully",
                            "content": {
                                "application/json": {
                                    "schema": {"$ref": "#/components/schemas/StationAddResult"}
                                }
                            }
                        },
                        "400": {
                            "description": "Invalid request"
                        }
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "Station": {
                    "type": "object",
                    "properties": {
                        "changeuuid": {"type": "string"},
                        "stationuuid": {"type": "string"},
                        "serveruuid": {"type": "string"},
                        "name": {"type": "string"},
                        "url": {"type": "string"},
                        "url_resolved": {"type": "string"},
                        "homepage": {"type": "string"},
                        "favicon": {"type": "string"},
                        "tags": {"type": "string"},
                        "country": {"type": "string"},
                        "countrycode": {"type": "string"},
                        "state": {"type": "string"},
                        "language": {"type": "string"},
                        "languagecodes": {"type": "string"},
                        "votes": {"type": "integer"},
                        "lastchangetime": {"type": "string", "format": "date-time"},
                        "lastchangetime_iso8601": {"type": "string", "format": "date-time"},
                        "codec": {"type": "string"},
                        "bitrate": {"type": "integer"},
                        "hls": {"type": "integer"},
                        "lastcheckok": {"type": "integer"},
                        "lastchecktime": {"type": "string", "format": "date-time"},
                        "lastchecktime_iso8601": {"type": "string", "format": "date-time"},
                        "lastcheckoktime": {"type": "string", "format": "date-time"},
                        "lastcheckoktime_iso8601": {"type": "string", "format": "date-time"},
                        "lastlocalchecktime": {"type": "string", "format": "date-time"},
                        "lastlocalchecktime_iso8601": {"type": "string", "format": "date-time"},
                        "clicktimestamp": {"type": "string", "format": "date-time"},
                        "clicktimestamp_iso8601": {"type": "string", "format": "date-time"},
                        "clickcount": {"type": "integer"},
                        "clicktrend": {"type": "integer"},
                        "ssl_error": {"type": "integer"},
                        "geo_lat": {"type": "number", "format": "float"},
                        "geo_long": {"type": "number", "format": "float"}
                    }
                },
                "Country": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "iso_3166_1": {"type": "string"},
                        "stationcount": {"type": "integer"}
                    }
                },
                "Language": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "iso_639": {"type": "string"},
                        "stationcount": {"type": "integer"}
                    }
                },
                "Tag": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "stationcount": {"type": "integer"}
                    }
                },
                "Codec": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "stationcount": {"type": "integer"}
                    }
                },
                "State": {
                    "type": "object",
                    "properties": {
                        "name": {"type": "string"},
                        "country": {"type": "string"},
                        "stationcount": {"type": "integer"}
                    }
                },
                "Status": {
                    "type": "object",
                    "properties": {
                        "supported_version": {"type": "integer"},
                        "software_version": {"type": "string"},
                        "status": {"type": "string"},
                        "stations": {"type": "integer"},
                        "stations_broken": {"type": "integer"},
                        "tags": {"type": "integer"},
                        "clicks_last_hour": {"type": "integer"},
                        "clicks_last_day": {"type": "integer"},
                        "languages": {"type": "integer"},
                        "countries": {"type": "integer"}
                    }
                },
                "ResultMessage": {
                    "type": "object",
                    "properties": {
                        "ok": {"type": "boolean"},
                        "message": {"type": "string"}
                    }
                },
                "StationAddResult": {
                    "type": "object",
                    "properties": {
                        "ok": {"type": "boolean"},
                        "message": {"type": "string"},
                        "uuid": {"type": "string"}
                    }
                },
                "StationCheck": {
                    "type": "object",
                    "properties": {
                        "checkuuid": {"type": "string"},
                        "stationuuid": {"type": "string"},
                        "source": {"type": "string"},
                        "codec": {"type": "string"},
                        "bitrate": {"type": "integer"},
                        "hls": {"type": "integer"},
                        "checkok": {"type": "integer"},
                        "checktime": {"type": "string", "format": "date-time"},
                        "url": {"type": "string"}
                    }
                },
                "StationClick": {
                    "type": "object",
                    "properties": {
                        "clickuuid": {"type": "string"},
                        "stationuuid": {"type": "string"},
                        "clicktime": {"type": "string", "format": "date-time"},
                        "clicktime_iso8601": {"type": "string", "format": "date-time"}
                    }
                }
            }
        },
        "tags": [
            {"name": "stations", "description": "Operations related to radio stations"},
            {"name": "countries", "description": "Operations related to countries"},
            {"name": "languages", "description": "Operations related to languages"},
            {"name": "tags", "description": "Operations related to tags"},
            {"name": "codecs", "description": "Operations related to codecs"},
            {"name": "states", "description": "Operations related to states"},
            {"name": "stats", "description": "Operations related to API statistics"},
            {"name": "checks", "description": "Operations related to station checks"},
            {"name": "clicks", "description": "Operations related to station clicks"}
        ]
    })
}

use std::fs;
use std::path::Path;

// Function to serve Swagger UI files from the static directory
pub fn get_swagger_ui_file(file_path: &str, static_dir: &str) -> Option<Vec<u8>> {
    let path = if file_path.is_empty() || file_path == "/" {
        format!("{}/swagger-ui/index.html", static_dir)
    } else {
        // Ensure we don't have double slashes by properly handling the path
        let clean_path = file_path.trim_start_matches('/');
        format!("{}/swagger-ui/{}", static_dir, clean_path)
    };
    
    match fs::read(Path::new(&path)) {
        Ok(content) => {
            Some(content)
        },
        Err(e) => {
            error!("Error reading file {}: {}", path, e);
            None
        }
    }
}
