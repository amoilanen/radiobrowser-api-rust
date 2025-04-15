use crate::api::data::StationExport;
use crate::db::DbConnection;
use chrono::{DateTime, NaiveDateTime, Utc};
use flate2::write::GzEncoder;
use flate2::Compression;
use regex::Regex;
use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};

/// Export all radio streams from the database to a gzipped JSON file
///
/// # Arguments
///
/// * `conn` - Database connection implementing DbConnection trait
/// * `filepath` - Path where the gzipped JSON file will be saved
///
/// # Returns
///
/// Result with the number of exported stations or an error
pub fn export_stations_to_json<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    filepath: P,
) -> Result<usize, Box<dyn Error>> {
    // Get all stations from database
    debug!("Starting station export to gzipped JSON");
    let stations = conn.get_stations_basic_by_all()?;

    // Convert database stations to export format
    let exports: Vec<StationExport> = stations
        .iter()
        .map(|station| StationExport {
            stationuuid: station.stationuuid.clone(),
            name: station.name.clone(),
            url_stream: station.url.clone(),
            url_homepage: station.homepage.clone(),
            url_favicon: station.favicon.clone(),
            tags: station.tags.clone(),
            iso_3166_1: station.countrycode.clone(),
            iso_3166_2: station.iso_3166_2.clone(),
            iso_639: if station.languagecodes.is_empty() {
                None
            } else {
                Some(station.languagecodes.clone())
            },
            geo_lat: station.geo_lat,
            geo_long: station.geo_long,
        })
        .collect();

    let station_count = exports.len();
    debug!("Exporting {} stations to gzipped JSON", station_count);

    // Serialize to JSON
    let json = serde_json::to_string(&exports)?;

    // Create a gzip encoder with high compression level
    let file = File::create(filepath)?;
    let mut encoder = GzEncoder::new(file, Compression::best());

    // Write compressed JSON data
    encoder.write_all(json.as_bytes())?;
    encoder.finish()?;

    debug!(
        "Export completed with {} stations (gzip compressed)",
        station_count
    );
    Ok(station_count)
}

/// Generate a timestamped filename for automatic backup
pub fn generate_backup_filename(prefix: &str, extension: &str) -> String {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    format!("{}{}.{}", prefix, timestamp, extension)
}

/// Generate a timestamped filename for manual backup
/// This uses a different format to distinguish from automatic backups
pub fn generate_manual_backup_filename(prefix: &str, extension: &str) -> String {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    format!("{}_manual_{}.{}", prefix, timestamp, extension)
}

/// Parse a timestamp from a filename, expected format: prefixYYYYMMDD_HHMMSS.extension
fn parse_timestamp_from_filename(filename: &str, prefix: &str) -> Option<DateTime<Utc>> {
    // Create a regex pattern to match the timestamp in the filename
    // This assumes format: prefixYYYYMMDD_HHMMSS.extension
    let regex_pattern = format!(r"{}(\d{{8}})_(\d{{6}})", prefix);
    
    if let Ok(re) = Regex::new(&regex_pattern) {
        if let Some(captures) = re.captures(filename) {
            if captures.len() >= 3 {
                let date_part = captures.get(1).unwrap().as_str(); // YYYYMMDD
                let time_part = captures.get(2).unwrap().as_str(); // HHMMSS
                
                // Try to parse the date and time parts
                if let Ok(dt) = NaiveDateTime::parse_from_str(
                    &format!("{}{}", date_part, time_part),
                    "%Y%m%d%H%M%S"
                ) {
                    return Some(DateTime::from_naive_utc_and_offset(dt, Utc));
                }
            }
        }
    }
    
    None
}

/// Creates a manual backup of radio stations
///
/// # Arguments
///
/// * `conn` - Database connection
/// * `output_dir` - Directory where the backup will be saved
///
/// # Returns
///
/// Result with the path to the created backup file
pub fn create_manual_backup<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    output_dir: P,
) -> Result<PathBuf, Box<dyn Error>> {
    let backup_dir = output_dir.as_ref();

    // Create backup directory if it doesn't exist
    if !backup_dir.exists() {
        fs::create_dir_all(backup_dir)?;
        debug!("Created backup directory: {}", backup_dir.display());
    }

    // Generate a unique filename for manual backup
    let filename = generate_manual_backup_filename("radiobrowser_stations", "json.gz");
    let filepath = backup_dir.join(&filename);

    // Export stations to the file
    export_stations_to_json(conn, &filepath)?;
    info!("Manual backup created at: {}", filepath.display());

    Ok(filepath)
}

/// Information about a backup file
struct BackupFileInfo {
    path: PathBuf,
    timestamp: DateTime<Utc>,
}

/// Manages backups with rotation
///
/// # Arguments
///
/// * `conn` - Database connection
/// * `backup_dir` - Directory where backups are stored
/// * `max_age` - Maximum age of the most recent backup (in seconds)
/// * `max_backups` - Maximum number of backups to keep
///
/// # Returns
///
/// Result with optional filepath of newly created backup (if created) or an error
pub fn manage_backups<P: AsRef<Path>, C: DbConnection>(
    conn: &C,
    backup_dir: P,
    max_age: u64,
    max_backups: usize,
) -> Result<Option<PathBuf>, Box<dyn Error>> {
    let backup_dir_path = backup_dir.as_ref();

    // Create backup directory if it doesn't exist
    if !backup_dir_path.exists() {
        fs::create_dir_all(backup_dir_path)?;
        debug!("Created backup directory: {}", backup_dir_path.display());
    }

    // Find all existing backups with creation time
    let prefix = "radiobrowser_stations_";
    let extension = "json.gz";
    let mut backups = find_existing_backups(backup_dir_path, &prefix, &extension)?;

    // Sort backups by timestamp from filename (newest first)
    backups.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    // Track station count for the new backup if we create one
    let mut new_station_count: Option<usize> = None;
    
    // Check if we need to create a new backup
    let new_backup_path = if needs_new_backup(&backups, max_age)? {
        // Create new backup
        let filename = generate_backup_filename(prefix, extension);
        let new_backup_path = backup_dir_path.join(&filename);

        // Export stations and get count
        let station_count = export_stations_to_json(conn, &new_backup_path)?;
        new_station_count = Some(station_count);
        debug!("Created new backup with {} stations: {}", station_count, new_backup_path.display());

        // Create or update 'latest' symbolic link
        let latest_link_path = backup_dir_path.join("radiobrowser_stations_latest.json.gz");
        if latest_link_path.exists() {
            // Remove existing symlink
            fs::remove_file(&latest_link_path)?;
        }
        
        // Create new symlink (Unix-only)
        unix_fs::symlink(&filename, &latest_link_path)?;
        
        debug!("Updated 'latest' symbolic link: {}", latest_link_path.display());

        // Add new backup to the list
        backups.insert(
            0,
            BackupFileInfo {
                path: new_backup_path.clone(),
                timestamp: Utc::now(),
            },
        );

        Some(new_backup_path)
    } else {
        None
    };

    // Rotate backups if needed
    let rotated_count = rotate_backups(backups, max_backups)?;
    
    // Log summary of backup operations
    match &new_backup_path {
        Some(path) => {
            // Use the station count we already saved
            info!("Backup management completed: Created new backup at {} with {} stations, rotated {} old backups", 
                 path.display(), new_station_count.unwrap_or(0), rotated_count);
        },
        None => {
            if rotated_count > 0 {
                info!("Backup management completed: No new backup needed, rotated {} old backups", rotated_count);
            } else {
                debug!("Backup management completed: No new backup needed, no backups rotated");
            }
        }
    };

    Ok(new_backup_path)
}

/// Checks if a new backup needs to be created based on the age of the most recent backup
fn needs_new_backup(
    backups: &[BackupFileInfo],
    max_age_seconds: u64,
) -> Result<bool, Box<dyn Error>> {
    if backups.is_empty() {
        // No backups exist, create one
        return Ok(true);
    }

    // Check the age of the most recent backup
    let now = Utc::now();
    let latest_backup = &backups[0]; // Backups are sorted with newest first
    
    let duration = now.signed_duration_since(latest_backup.timestamp);
    Ok(duration.num_seconds() as u64 > max_age_seconds)
}

/// Find all existing backups in the directory matching the prefix
fn find_existing_backups(dir: &Path, prefix: &str, extension: &str) -> Result<Vec<BackupFileInfo>, Box<dyn Error>> {
    let mut backups = Vec::new();

    if !dir.exists() {
        return Ok(backups);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                // Skip the "latest" symlink
                if filename.contains("latest") {
                    continue;
                }
                
                // Match the pattern using a simple check
                if filename.starts_with(&prefix[..prefix.len() - 1])
                    && filename.ends_with(extension)
                {
                    // Try to parse the date from the filename
                    if let Some(timestamp) = parse_timestamp_from_filename(filename, prefix) {
                        backups.push(BackupFileInfo { 
                            path, 
                            timestamp
                        });
                    } else {
                        // Skip files that don't match our timestamp format
                        debug!("Skipping file with invalid timestamp format: {}", filename);
                    }
                }
            }
        }
    }

    Ok(backups)
}

/// Rotate backups, removing the oldest ones until we're under the max limit
/// Returns the number of backups that were removed
fn rotate_backups(backups: Vec<BackupFileInfo>, max_backups: usize) -> Result<usize, Box<dyn Error>> {
    if backups.len() <= max_backups {
        return Ok(0);
    }

    let _to_remove = backups.len() - max_backups;
    let mut removed = 0;

    // Remove oldest backups (they are sorted with newest first)
    for backup in backups.into_iter().skip(max_backups) {
        if let Err(e) = fs::remove_file(&backup.path) {
            warn!(
                "Failed to remove old backup {}: {}",
                backup.path.display(),
                e
            );
        } else {
            debug!("Removed old backup: {}", backup.path.display());
            removed += 1;
        }
    }

    Ok(removed)
}
