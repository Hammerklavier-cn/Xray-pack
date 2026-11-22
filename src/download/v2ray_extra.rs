use crate::{
    COLLECTED_FILES, REPOSITORY_DIR, TEMP_DIR,
    errors::{PackError, PackResult},
};

fn copy_service_file(file_name: &str) -> PackResult<()> {
    let repo_dir = REPOSITORY_DIR.get().unwrap();
    let src = repo_dir
        .join("release/config/systemd/system")
        .join(file_name);
    let dest = TEMP_DIR.join(file_name);

    if !src.is_file() {
        return Err(PackError::ReadFailed(src));
    }

    std::fs::copy(&src, &dest).map_err(|_| PackError::CopyFailed(src, dest.clone()))?;
    log::info!("Copied {file_name}");

    COLLECTED_FILES.lock().unwrap().push(dest);
    Ok(())
}

/// Copy v2ray systemd service files from the repository (v2ray.service and v2ray@.service)
pub fn copy_v2ray_services() -> PackResult<()> {
    copy_service_file("v2ray.service")?;
    copy_service_file("v2ray@.service")?;
    Ok(())
}
