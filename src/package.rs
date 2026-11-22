use std::collections::HashSet;
use std::io::{BufReader, copy};
use std::path::{Path, PathBuf};

use crate::{
    ARGS, COLLECTED_FILES, REPOSITORY_DIR, TEMP_DIR,
    errors::{PackError, PackResult},
};

fn compress_zip() -> PackResult<PathBuf> {
    let args = ARGS.get().unwrap();
    let repo_dir = REPOSITORY_DIR.get().unwrap();
    let name = format!(
        "{}.zip",
        args.target
            .artifact_stem(&args.go_target.goos, &args.go_target.goarch)
    );

    let zip_path = TEMP_DIR.join(&name);
    let file_writer =
        std::fs::File::create(&zip_path).map_err(|_| PackError::CreateFailed(zip_path.clone()))?;
    let mut zip_writer = zip::ZipWriter::new(file_writer);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    log::debug!(
        "Created zip file: {}. All files will be compressed into it.",
        zip_path.display()
    );

    // Get collected files and add README.md and LICENSE from the repository.
    let mut files = COLLECTED_FILES.lock().unwrap().clone();
    files.push(repo_dir.join("README.md"));
    files.push(repo_dir.join("LICENSE"));

    let mut seen = HashSet::new();
    for file in &files {
        if !file.is_file() {
            return Err(PackError::ReadFailed(file.clone()));
        }

        let Some(file_name) = file.file_name().and_then(|name| name.to_str()) else {
            return Err(PackError::ReadFailed(file.clone()));
        };

        if !seen.insert(file_name.to_string()) {
            log::warn!(
                "Skipping duplicate archive entry `{file_name}` from {}",
                file.display()
            );
            continue;
        }

        log::debug!("Compressing {}", file.display());
        let file_reader =
            std::fs::File::open(file).map_err(|_| PackError::ReadFailed(file.clone()))?;
        let mut reader = BufReader::new(file_reader);

        zip_writer.start_file(file_name, options)?;
        copy(&mut reader, &mut zip_writer)?;
    }

    zip_writer.finish()?;
    log::info!("All files packaged.");

    Ok(zip_path)
}

fn copy_to_output(zip_path: &Path) -> PackResult<()> {
    let args = ARGS.get().unwrap();
    let output_dir = &args.path_options.output_path;

    std::fs::create_dir_all(output_dir).map_err(|_| PackError::CreateFailed(output_dir.clone()))?;

    let file_name = zip_path
        .file_name()
        .ok_or_else(|| PackError::ReadFailed(zip_path.to_path_buf()))?;
    let release_path = output_dir.join(file_name);

    std::fs::copy(zip_path, &release_path)
        .map_err(|_| PackError::CopyFailed(zip_path.to_path_buf(), release_path.clone()))?;

    log::info!("Copied the package to {}", release_path.display());
    Ok(())
}

pub fn package_all() -> PackResult<()> {
    let zip_path = compress_zip()?;
    copy_to_output(&zip_path)
}
