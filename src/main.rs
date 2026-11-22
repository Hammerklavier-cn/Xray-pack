use std::sync::{Mutex, OnceLock};
use std::{path::PathBuf, sync::LazyLock};

use clap::Parser;

// `openssl-sys` is pinned in Cargo.toml so that git2 uses the vendored OpenSSL
// build on non-macOS platforms. Referencing it here keeps Cargo from reporting
// it as an unused dependency.
extern crate openssl_sys as _;

use crate::cli::CompileTarget;
use crate::download::geodat::download_geodat;
use crate::download::v2ray_extra::copy_v2ray_services;
use crate::download::wintun::{WinPlatform, download_and_extract_wintun};
use crate::errors::{PackError, PackResult};
use crate::package::package_all;

mod cli;
mod compile;
mod download;
mod errors;
mod package;
mod repo;

static TEMP_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    // Include the PID so concurrent builds (for example a CI matrix) do not
    // delete each other's temporary files.
    let temp_dir = std::env::temp_dir().join(format!("xray-pack-{}", std::process::id()));
    if temp_dir.exists() {
        log::debug!(
            "Removing existing temporary directory at {}",
            temp_dir.display()
        );
        std::fs::remove_dir_all(&temp_dir)
            .map_err(|_| PackError::DeleteFailed(temp_dir.clone()))
            .unwrap();
    }
    log::debug!("Creating temporary directory at {}", temp_dir.display());
    std::fs::create_dir_all(&temp_dir).unwrap_or_else(|_| {
        panic!(
            "Failed to create temporary directory at {}",
            temp_dir.display()
        )
    });
    temp_dir
});

static REPOSITORY_DIR: OnceLock<PathBuf> = OnceLock::new();

static ARGS: OnceLock<cli::Args> = OnceLock::new();

/// A global collection of file paths that have been downloaded or compiled.
/// These files will be packaged together at the end.
pub static COLLECTED_FILES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Remove the temporary directory when the build finishes.
///
/// Set `XRAY_PACK_KEEP_TEMP=1` to keep it around for debugging.
struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        if std::env::var_os("XRAY_PACK_KEEP_TEMP").is_some() {
            log::info!("Keeping temporary directory at {}", self.0.display());
            return;
        }

        log::debug!("Cleaning temporary directory at {}", self.0.display());
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            log::warn!(
                "Failed to remove temporary directory at {}: {error}",
                self.0.display()
            );
        }
    }
}

// check prerequisites
fn check_prerequisites() -> PackResult<()> {
    // Currently only Go compiler is required.
    let prerequisites = ["go"];

    // check if prerequisites are in PATH
    for prerequisite in prerequisites {
        if which::which(prerequisite).is_err() {
            return Err(PackError::MissingDependency(prerequisite.to_string()));
        }
    }

    Ok(())
}

fn run() -> PackResult<()> {
    let args = ARGS.get_or_init(cli::Args::parse);

    // Initialize logging.
    // If `RUST_LOG` is not set, set it to `debug` if verbose is true, otherwise `info`.
    match (std::env::var("RUST_LOG"), args.verbose) {
        (Err(_), true) => unsafe { std::env::set_var("RUST_LOG", "debug") },
        (Err(_), false) => unsafe { std::env::set_var("RUST_LOG", "info") },
        _ => {}
    };

    env_logger::init();

    // check prerequisites
    check_prerequisites()?;

    // The guard is created after the CLI has been parsed, so `--help` and
    // `--version` do not create or delete anything.
    let _temp_dir_guard = TempDirGuard(TEMP_DIR.clone());

    let commid = repo::setup_repository()?;

    // Build Xray-core or v2ray-core
    compile::build_xray(&commid)?;

    download_geodat(args.download_options.region)?;

    // Download target-specific files
    match &args.target {
        CompileTarget::Xray { .. } => {
            if args.go_target.goos.eq_ignore_ascii_case("windows") {
                let platform = args.go_target.goarch.parse::<WinPlatform>()?;
                download_and_extract_wintun(platform)?;
            }
        }
        CompileTarget::V2ray { .. } => {
            copy_v2ray_services()?;
        }
    }

    package_all()?;

    Ok(())
}

fn main() {
    // ferritls requires its default crypto provider to be installed before
    // reqwest performs any TLS operations.
    let _ = ferritls_rustls::default_provider().install_default();

    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
