use std::{path::Path, process::Command};

use crate::{
    ARGS, COLLECTED_FILES, REPOSITORY_DIR, TEMP_DIR,
    cli::CompileTarget,
    errors::{PackError, PackResult},
};

/// Directory where `go build` writes the compiled binary.
///
/// The binary is staged in a sub-directory because `--from-source` clones the
/// repository into `TEMP_DIR/<core>`, which is also the file name of the
/// binary on non-Windows targets. If `-o` pointed at that existing directory,
/// `go build` would try to write `<core>/main` and fail.
fn build_dir(temp_dir: &Path) -> std::path::PathBuf {
    temp_dir.join("build")
}

pub fn build_xray(commid: &str) -> PackResult<()> {
    let args = ARGS.get().unwrap();
    let repository_dir = REPOSITORY_DIR
        .get()
        .ok_or_else(|| PackError::BuildFailed("repository directory is not set".to_string()))?;

    let output_name = args.target.binary_name(&args.go_target.goos);
    let output_dir = build_dir(&TEMP_DIR);
    std::fs::create_dir_all(&output_dir)
        .map_err(|_| PackError::CreateFailed(output_dir.clone()))?;
    let output_path = output_dir.join(&output_name);

    log::debug!("Building {} in {}", args.target, repository_dir.display());

    let gcflags = args.target.gcflags();
    let ldflags = match (args.target.ldflags(), &args.target) {
        (Some(ldflags), _) => ldflags.to_string(),
        (None, CompileTarget::V2ray { .. }) => "-s -w -buildid=".to_string(),
        (None, CompileTarget::Xray { .. }) => {
            format!("-X github.com/xtls/xray-core/core.build={commid} -s -w -buildid=")
        }
    };

    let mut cmd = Command::new("go");
    cmd.current_dir(repository_dir)
        .env("GOOS", &args.go_target.goos)
        .env("GOARCH", &args.go_target.goarch)
        .env(
            "CGO_ENABLED",
            std::env::var("CGO_ENABLED").unwrap_or_else(|_| "0".to_string()),
        )
        .args([
            "build",
            "-o",
            output_path
                .to_str()
                .ok_or_else(|| PackError::CreateFailed(output_path.clone()))?,
            "-trimpath",
            "-buildvcs=false",
            "-gcflags",
            gcflags,
            "-ldflags",
            &ldflags,
        ]);

    if args.verbose {
        cmd.arg("-v");
    }
    cmd.arg("./main");

    // Run the compiler exactly once and capture its output so failures are
    // reported with the real compiler diagnostics.
    let output = cmd
        .output()
        .map_err(|e| PackError::BuildFailed(format!("failed to start `go`: {e}")))?;

    if args.verbose {
        if !output.stdout.is_empty() {
            log::debug!(
                "go build stdout:\n{}",
                String::from_utf8_lossy(&output.stdout)
            );
        }
        if !output.stderr.is_empty() {
            log::debug!(
                "go build stderr:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(PackError::BuildFailed(if stderr.is_empty() {
            format!("`go build` exited with {}", output.status)
        } else {
            stderr
        }));
    }

    if !output_path.is_file() {
        return Err(PackError::BuildFailed(format!(
            "`go build` succeeded but {} was not produced",
            output_path.display()
        )));
    }

    log::info!("{} built at {}", args.target, output_path.display());

    // Add the compiled binary to the collected files
    COLLECTED_FILES.lock().unwrap().push(output_path);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_output_is_kept_out_of_the_source_checkout() {
        let temp_dir = Path::new("/tmp/xray-pack-1");
        let output = build_dir(temp_dir).join("xray");

        // `-s` clones the core into `TEMP_DIR/xray`, so the binary must not be
        // written to that path (see the regression in the CI build).
        assert_ne!(output, temp_dir.join("xray"));
        assert_eq!(output, temp_dir.join("build").join("xray"));
    }
}
