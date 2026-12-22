use std::path::Path;

use git2::{FetchOptions, Object, ProxyOptions, Reference, Repository, build::RepoBuilder};

use crate::{ARGS, REPOSITORY_DIR, TEMP_DIR, errors::PackResult};

fn get_https_proxy() -> Option<String> {
    if let Ok(proxy) = std::env::var("HTTPS_PROXY") {
        Some(proxy)
    } else if let Ok(proxy) = std::env::var("https_proxy") {
        Some(proxy)
    } else if let Ok(proxy) = std::env::var("ALL_PROXY") {
        Some(proxy)
    } else {
        std::env::var("all_proxy").ok()
    }
}

/// Resolve a tag, branch or commit.
///
/// `git2` only knows about the local refs after a clone. A branch that is not
/// the default one is only available as `origin/<branch>`, so fall back to that
/// before giving up.
fn resolve_revision<'repo>(
    repo: &'repo Repository,
    version: &str,
) -> PackResult<(Object<'repo>, Option<Reference<'repo>>)> {
    match repo.revparse_ext(version) {
        Ok(revision) => Ok(revision),
        Err(local_error) => {
            let remote_version = if version.starts_with("origin/") {
                version.to_string()
            } else {
                format!("origin/{version}")
            };
            repo.revparse_ext(&remote_version)
                .map_err(|_| local_error.into())
        }
    }
}

fn checkout_revision(repo: &Repository, version: &str) -> PackResult<()> {
    let (object, reference) = resolve_revision(repo, version)?;
    repo.checkout_tree(&object, None)?;

    match reference {
        Some(reference) => {
            let reference_name = reference.name().unwrap_or_default();

            if reference_name.starts_with("refs/heads/") {
                repo.set_head(reference_name)?;
            } else if reference_name.starts_with("refs/remotes/") {
                // Turn the remote tracking branch into a local branch so that
                // the checkout looks like a normal `git checkout <branch>`.
                let shorthand = reference.shorthand().unwrap_or_default();
                if let Some(branch_name) = shorthand.strip_prefix("origin/") {
                    let commit = repo.find_commit(object.id())?;
                    repo.branch(branch_name, &commit, true)?;
                    repo.set_head(&format!("refs/heads/{branch_name}"))?;
                } else {
                    repo.set_head_detached(object.id())?;
                }
            } else {
                // Tags and any other refs are checked out detached so the
                // build always uses exactly the requested revision.
                repo.set_head_detached(object.id())?;
            }
        }
        None => repo.set_head_detached(object.id())?,
    }

    Ok(())
}

fn clone_repository(url: &str, dest: &Path) -> PackResult<Repository> {
    if dest.exists() {
        log::debug!("Removing stale clone at {}", dest.display());
        if dest.is_dir() {
            std::fs::remove_dir_all(dest)?;
        } else {
            std::fs::remove_file(dest)?;
        }
    }

    let repo = match get_https_proxy() {
        Some(proxy) => {
            log::debug!("Cloning {url} to {} with proxy {proxy}", dest.display());
            let mut proxy_opts = ProxyOptions::new();
            proxy_opts.url(&proxy)?;
            let mut fetch_opts = FetchOptions::new();
            fetch_opts.proxy_options(proxy_opts);

            RepoBuilder::new()
                .fetch_options(fetch_opts)
                .clone(url, dest)?
        }
        None => {
            log::debug!("Cloning {url} to {}", dest.display());
            RepoBuilder::new().clone(url, dest)?
        }
    };

    Ok(repo)
}

/// This function returns `git describe` result
pub fn setup_repository() -> PackResult<String> {
    let args = ARGS.get().unwrap();

    let repo = if args.path_options.from_source {
        clone_repository(
            args.target.repo_url(),
            &TEMP_DIR.join(args.target.core_name()),
        )?
    } else {
        log::debug!(
            "Open {} repository at {}",
            args.target,
            args.path_options.source_path.display()
        );
        Repository::open(&args.path_options.source_path)?
    };

    let workdir = repo
        .workdir()
        .ok_or_else(|| {
            git2::Error::from_str("the selected repository is bare and has no working directory")
        })?
        .to_path_buf();

    REPOSITORY_DIR
        .set(workdir)
        .map_err(|_| git2::Error::from_str("repository directory is already initialized"))?;

    log::info!(
        "{} repository locates at {}",
        args.target,
        REPOSITORY_DIR.get().unwrap().display()
    );

    log::debug!(
        "Checking out {} version {}",
        args.target,
        args.target.repo_version()
    );
    checkout_revision(&repo, args.target.repo_version())?;
    log::info!(
        "Switch to {} version {}",
        args.target,
        args.target.repo_version()
    );

    // Get result of (git describe --always --dirty)
    let describe_result = repo
        .describe(git2::DescribeOptions::new().describe_tags())
        .and_then(|describe| describe.format(None))
        .ok()
        .map(|description| description.trim().to_string())
        .filter(|description| !description.is_empty());

    let commid = match describe_result {
        Some(description) => description,
        None => match repo.head().ok().and_then(|head| head.target()) {
            Some(oid) => oid.to_string(),
            // Fall back to the object we just checked out if HEAD is unborn.
            None => resolve_revision(&repo, args.target.repo_version())?
                .0
                .id()
                .to_string(),
        },
    };

    log::info!("Current commit id: {commid}");

    Ok(commid)
}
