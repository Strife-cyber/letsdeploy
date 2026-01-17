mod pull;
mod zips;

/// Enum representing the type of source for a subproject update.
#[derive(Debug, Clone, Copy)]
pub enum SourceType {
    /// A Git repository (supports cloning or pulling updates)
    Git,
    /// A ZIP archive (download and extract)
    Zip,
}

/// Fully configurable update for a subproject from Git or ZIP.
///
/// # Parameters
/// - `url`: The URL of the subproject (Git repo or ZIP archive).
/// - `path`: The local path where the subproject should be updated.
/// - `source`: The type of source (`SourceType::Git` or `SourceType::Zip`).
/// - `git_origin`: Optional remote name for Git (default: `"origin"`).
/// - `git_branch`: Optional branch name for Git (default: `"main"`).
/// - `git_conflict_strategy`: Conflict resolution strategy for Git merges:
///     - `"local"`: Keep local changes
///     - `"remote"`: Overwrite local with remote
///     - `"abort"`: Do nothing if conflicts occur
/// - `zip_overwrite`: Whether to overwrite existing files when extracting ZIP (default: `true`)
///
/// # Errors
/// Returns an error if the update fails (network issues, Git errors, extraction errors, etc.).
///
/// # Example
/// ```no_run
/// use my_module::{update_subproject, SourceType};
///
/// // Update Git project with conflict strategy "remote"
/// update_subproject(
///     "https://github.com/user/project.git",
///     "./local_project",
///     SourceType::Git,
///     Some("origin"),
///     Some("develop"),
///     "remote",
///     true
/// ).unwrap();
///
/// // Update ZIP project and overwrite existing files
/// update_subproject(
///     "https://example.com/archive.zip",
///     "./local_zip_project",
///     SourceType::Zip,
///     None,
///     None,
///     "abort",
///     true
/// ).unwrap();
/// ```
pub fn update_repo(
    url: &str,
    path: &str,
    source: SourceType,
    git_origin: Option<&str>,
    git_branch: Option<&str>,
    git_conflict_strategy: &str,
    //zip_overwrite: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    match source {
        SourceType::Git => {
            pull::update_git_repo(
                url,
                path,
                git_origin,
                git_branch,
                git_conflict_strategy,
            )?;
        }
        SourceType::Zip => {
            // Currently our ZIP function always overwrites; you could extend it to respect zip_overwrite
            zips::update_from_zip(url, path)?;
        }
    }
    Ok(())
}
