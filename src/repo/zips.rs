use std::fs::{self, File};
use std::io::{Write};
use std::path::Path;
use reqwest::blocking::get;
use zip::ZipArchive;

/// Downloads a ZIP file from a URL and extracts it to the given local path.
///
/// # Parameters
/// - `url`: The URL of the ZIP file to download.
/// - `path`: The local directory where the ZIP contents should be extracted.
///
/// # Behavior
/// - Creates the target directory if it does not exist.
/// - Uses a temporary file to avoid partial extraction if download fails.
/// - Overwrites existing files in the target directory.
///
/// # Errors
/// Returns an error if:
/// - The download fails
/// - The ZIP file is invalid
/// - Files cannot be written to the target directory
///
/// # Example
/// ```no_run
/// update_from_zip(
///     "https://example.com/archive.zip",
///     "/path/to/extract"
/// )?;
/// ```
pub fn update_from_zip(url: &str, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let target_path = Path::new(path);

    // Ensure target directory exists
    fs::create_dir_all(target_path)?;

    // Download ZIP content
    let response = get(url)
        .map_err(|e| format!("Failed to download '{}': {}", url, e))?
        .bytes()
        .map_err(|e| format!("Failed to read bytes from '{}': {}", url, e))?;

    // Use a temporary file to avoid partial extraction on failure
    let tmp_file_path = target_path.join(".tmp_download.zip");
    {
        let mut tmp_file = File::create(&tmp_file_path)?;
        tmp_file.write_all(&response)?;
    }

    // Open and extract ZIP
    let tmp_file = File::open(&tmp_file_path)?;
    let mut zip = ZipArchive::new(tmp_file)
        .map_err(|e| format!("Failed to read ZIP archive '{}': {}", tmp_file_path.display(), e))?;

    zip.extract(target_path)
        .map_err(|e| format!("Failed to extract ZIP to '{}': {}", target_path.display(), e))?;

    // Remove temporary file
    fs::remove_file(tmp_file_path)?;

    Ok(())
}
