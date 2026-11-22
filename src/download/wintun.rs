use std::{fmt::Display, path::Path, str::FromStr};

use crate::{
    COLLECTED_FILES, TEMP_DIR,
    download::download_file,
    errors::{PackError, PackResult},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinPlatform {
    X86,
    Amd64,
    Arm,
    Arm64,
}

impl Display for WinPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WinPlatform::X86 => write!(f, "x86"),
            WinPlatform::Amd64 => write!(f, "amd64"),
            WinPlatform::Arm => write!(f, "arm"),
            WinPlatform::Arm64 => write!(f, "arm64"),
        }
    }
}

impl FromStr for WinPlatform {
    type Err = PackError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "386" | "i386" | "x86" => Ok(WinPlatform::X86),
            "amd64" | "x86_64" => Ok(WinPlatform::Amd64),
            "arm" => Ok(WinPlatform::Arm),
            "arm64" | "aarch64" => Ok(WinPlatform::Arm64),
            other => Err(PackError::UnsupportedPlatform(other.to_string())),
        }
    }
}

const WINTUN_URL: &str = "https://www.wintun.net/builds/wintun-0.14.1.zip";

fn extract_zip_entry(zip_path: &Path, entry: &str, dest: &Path) -> PackResult<()> {
    let reader =
        std::fs::File::open(zip_path).map_err(|_| PackError::ReadFailed(zip_path.to_path_buf()))?;
    let mut zip = zip::ZipArchive::new(reader)?;
    let mut zip_file = zip.by_path(entry)?;

    let mut writer =
        std::fs::File::create(dest).map_err(|_| PackError::CreateFailed(dest.to_path_buf()))?;

    std::io::copy(&mut zip_file, &mut writer)
        .map_err(|_| PackError::CopyFailed(zip_path.to_path_buf(), dest.to_path_buf()))?;

    Ok(())
}

/// Download wintun and extract .dll according to platform. Also extract the LICENSE file.
pub fn download_and_extract_wintun(platform: WinPlatform) -> PackResult<()> {
    let zip_path = TEMP_DIR.join("wintun.zip");

    // Download wintun
    download_file(WINTUN_URL, &zip_path)?;
    log::info!("Downloaded wintun");

    // 1. Extract dll
    let dll_path = TEMP_DIR.join("wintun.dll");
    log::debug!("Extracting wintun.dll from {}...", zip_path.display());
    extract_zip_entry(
        &zip_path,
        &format!("wintun/bin/{platform}/wintun.dll"),
        &dll_path,
    )?;

    // 2. Extract license
    let license_path = TEMP_DIR.join("LICENSE-wintun.txt");
    log::debug!("Extracting wintun LICENSE...");
    extract_zip_entry(&zip_path, "wintun/LICENSE.txt", &license_path)?;

    log::info!("Extracted wintun dll and LICENSE");

    // Add wintun.dll and LICENSE-wintun.txt to collected files
    COLLECTED_FILES.lock().unwrap().push(dll_path);
    COLLECTED_FILES.lock().unwrap().push(license_path);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_go_arch_names_to_wintun_directories() {
        assert_eq!("386".parse::<WinPlatform>().unwrap(), WinPlatform::X86);
        assert_eq!("x86_64".parse::<WinPlatform>().unwrap(), WinPlatform::Amd64);
        assert_eq!("AMD64".parse::<WinPlatform>().unwrap(), WinPlatform::Amd64);
        assert_eq!("arm".parse::<WinPlatform>().unwrap(), WinPlatform::Arm);
        assert_eq!(
            "aarch64".parse::<WinPlatform>().unwrap(),
            WinPlatform::Arm64
        );
    }

    #[test]
    fn rejects_unknown_architectures_instead_of_panicking() {
        assert!(matches!(
            "mips64".parse::<WinPlatform>(),
            Err(PackError::UnsupportedPlatform(_))
        ));
    }
}
