use crate::api::data::StationExport;
use crate::db::DbConnection;
use flate2::read::GzDecoder;
use std::error::Error;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Import error type
#[derive(Debug)]
pub enum ImportError {
    FileError(std::io::Error),
    JsonError(serde_json::Error),
    DbError(Box<dyn Error>),
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImportError::FileError(e) => write!(f, "File error: {}", e),
            ImportError::JsonError(e) => write!(f, "JSON error: {}", e),
            ImportError::DbError(e) => write!(f, "Database error: {}", e),
        }
    }
}

impl Error for ImportError {}

/// Detect if a file is gzip compressed
fn is_gzip_file<P: AsRef<Path>>(filepath: P) -> Result<bool, ImportError> {
    let file = File::open(filepath).map_err(ImportError::FileError)?;
    let mut reader = BufReader::new(file);
    let mut header = [0; 2];
    
    // Read the first two bytes to detect gzip header magic number (0x1f, 0x8b)
    if reader.read_exact(&mut header).is_err() {
        return Ok(false); // File too small, not a gzip file
    }
    
    Ok(header[0] == 0x1f && header[1] == 0x8b)
}

/// Import radio stations from a JSON file (compressed or uncompressed)
///
/// # Arguments
///
/// * `conn` - Database connection implementing DbConnection trait
/// * `filepath` - Path to the JSON file (can be gzipped or plain)
///
/// # Returns
///
/// Result with the number of imported stations or an error
pub fn import_stations_from_json<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    filepath: P,
) -> Result<usize, ImportError> {
    debug!("Starting station import from JSON file: {}", filepath.as_ref().display());
    
    // Open the file
    let file = File::open(&filepath).map_err(ImportError::FileError)?;
    let stations: Vec<StationExport>;
    
    // Check if file is gzipped
    if is_gzip_file(&filepath)? {
        debug!("Detected gzipped JSON file, decompressing");
        let decoder = GzDecoder::new(file);
        let reader = BufReader::new(decoder);
        stations = serde_json::from_reader(reader).map_err(ImportError::JsonError)?;
    } else {
        debug!("Detected plain JSON file");
        let reader = BufReader::new(file);
        stations = serde_json::from_reader(reader).map_err(ImportError::JsonError)?;
    }
    
    let count = stations.len();
    debug!("Parsed {} stations from JSON file", count);
    
    // Import stations to the database
    for station in &stations {
        conn.add_station_from_import(
            &station.stationuuid,
            &station.name,
            &station.url_stream,
            &station.url_homepage,
            &station.url_favicon,
            &station.tags,
            &station.iso_3166_1,
            station.iso_3166_2.as_deref(),
            station.iso_639.as_deref(),
            station.geo_lat,
            station.geo_long,
        ).map_err(|e| ImportError::DbError(e))?;
    }

    info!("Successfully imported {} stations", count);
    Ok(count)
}

/// Import radio stations from a file (auto-detect format)
///
/// # Arguments
///
/// * `conn` - Database connection implementing DbConnection trait
/// * `filepath` - Path to the file to import (can be gzipped or plain JSON)
///
/// # Returns
///
/// Result with the number of imported stations or an error
pub fn import_stations<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    filepath: P,
) -> Result<usize, ImportError> {
    let path = filepath.as_ref();
    
    // Check file extension
    if let Some(extension) = path.extension() {
        let ext = extension.to_string_lossy().to_lowercase();
        
        if ext == "json" || ext == "gz" {
            return import_stations_from_json(conn, path);
        }
    }
    
    // If no recognized extension, attempt to parse as JSON
    import_stations_from_json(conn, path)
}

/// Run the import process from the CLI
///
/// # Arguments
///
/// * `conn` - Database connection
/// * `import_path` - Path to the file or directory to import
///
/// # Returns
///
/// Result with total number of imported stations or an error
pub fn run_import<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    import_path: P,
) -> Result<usize, Box<dyn Error>> {
    let path = import_path.as_ref();
    
    if path.is_file() {
        // Import a single file
        let count = import_stations(conn, path)?;
        println!("Successfully imported {} stations from file: {}", count, path.display());
        return Ok(count);
    } else if path.is_dir() {
        // Import all files in directory
        let mut total_count = 0;
        
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();
            
            if file_path.is_file() {
                match import_stations(conn, &file_path) {
                    Ok(count) => {
                        println!("Imported {} stations from file: {}", count, file_path.display());
                        total_count += count;
                    },
                    Err(e) => {
                        warn!("Failed to import file {}: {}", file_path.display(), e);
                    }
                }
            }
        }
        
        println!("Total: imported {} stations from {} directory", total_count, path.display());
        return Ok(total_count);
    }
    
    Err(format!("Path does not exist or is not accessible: {}", path.display()).into())
}