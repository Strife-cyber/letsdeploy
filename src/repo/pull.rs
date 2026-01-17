use git2::{Error, FetchOptions, MergeOptions, Repository, RemoteCallbacks, ObjectType};

/// Updates or clones a Git repository at the given path.
///
/// # Parameters
/// - `url`: The Git repository URL (used for cloning if repo doesn't exist).
/// - `path`: The local path to the repository.
/// - `origin`: Optional name of the remote (default: `"origin"`).
/// - `branch`: Optional branch name to update (default: `"main"`).
/// - `conflict_strategy`: What to do if merge conflicts occur:
///     - `"local"`: Keep local changes (overwrite remote changes).
///     - `"remote"`: Accept remote changes (overwrite local changes).
///     - `"abort"`: Do nothing and report conflicts.
///
/// # Returns
/// - `Ok(())` if update/clone succeeds.
/// - `Err(Error)` if any Git operation fails.
///
/// # Example
/// ```no_run
/// update_git_repo(
///     "https://github.com/user/repo.git",
///     "/path/to/local/repo",
///     None,
///     None,
///     "remote"
/// )?;
/// ```
pub fn update_git_repo(
    url: &str,
    path: &str,
    origin: Option<&str>,
    branch: Option<&str>,
    conflict_strategy: &str,
) -> Result<(), Error> {
    let origin_name = origin.unwrap_or("origin");
    let branch_name = branch.unwrap_or("main");

    if std::path::Path::new(path).exists() {
        // Open existing repository
        let repo = Repository::open(path)?;

        // Set up fetch options with basic callbacks
        let mut fo = FetchOptions::new();
        let mut callbacks = RemoteCallbacks::new();
        callbacks.credentials(|_url, _username_from_url, _allowed_types| {
            git2::Cred::default()
        });
        fo.remote_callbacks(callbacks);

        // Fetch the latest changes from remote
        let mut remote = repo.find_remote(origin_name)?;
        remote.fetch(&[branch_name], Some(&mut fo), None)?;

        // Get the fetched commit
        let fetch_head = repo.find_reference("FETCH_HEAD")?;
        let fetch_commit = repo.reference_to_annotated_commit(&fetch_head)?;

        // Merge fetched commit into local branch
        let mut merge_opts = MergeOptions::new();
        repo.merge(&[&fetch_commit], Some(&mut merge_opts), None)?;

        let index = repo.index()?;

        if index.has_conflicts() {
            match conflict_strategy {
                "local" => {
                    // Keep local: reset index to local HEAD
                    let head = repo.head()?.peel(ObjectType::Commit)?;
                    repo.checkout_tree(&head, None)?;
                    repo.set_head(&format!("refs/heads/{}", branch_name))?;
                    eprintln!("Conflicts resolved by keeping local changes.");
                }
                "remote" => {
                    // Accept remote: reset to FETCH_HEAD
                    let fetch_commit_obj = repo.find_commit(fetch_commit.id())?;
                    repo.reset(fetch_commit_obj.as_object(), git2::ResetType::Hard, None)?;
                    eprintln!("Conflicts resolved by accepting remote changes.");
                }
                "abort" => {
                    eprintln!("Merge conflicts detected in repo at {}. Aborting merge.", path);
                }
                _ => {
                    eprintln!("Unknown conflict strategy '{}', aborting merge.", conflict_strategy);
                }
            }
        }

    } else {
        // Clone the repository if it doesn't exist
        Repository::clone(url, path)?;
        println!("Repository cloned to {}", path);
    }

    Ok(())
}
