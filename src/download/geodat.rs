use crate::{
    COLLECTED_FILES, TEMP_DIR,
    cli::Region,
    download::{download_file, download_file_content},
    errors::{PackError, PackResult},
};
use sha2::{Digest, Sha256};
use std::fs;

/// Download geoip and geosite files together with their checksums.
pub fn download_geodat(region: Region) -> PackResult<()> {
    let url = region.url();

    download_one("geoip.dat", url)?;
    download_one("geosite.dat", url)?;

    Ok(())
}

fn download_one(file_name: &str, base_url: &str) -> PackResult<()> {
    let file_path = TEMP_DIR.join(file_name);

    download_file(format!("{base_url}{file_name}"), &file_path)?;
    log::info!("Downloaded {file_name}");

    let checksum_content = download_file_content(format!("{base_url}{file_name}.sha256sum"))?;
    let expected_checksum = parse_sha256sum(&checksum_content)?;

    verify_sha256(&file_path, expected_checksum)?;
    log::info!("Verified {file_name} checksum");

    COLLECTED_FILES.lock().unwrap().push(file_path);

    Ok(())
}

/// Extract the digest from a `.sha256sum` file.
///
/// The files published by the geo rule repositories use the standard
/// `<digest>  <file name>` format, but some mirrors omit the file name.
fn parse_sha256sum(content: &str) -> PackResult<&str> {
    let digest = content
        .split_whitespace()
        .next()
        .ok_or_else(|| PackError::InvalidChecksum("file is empty".to_string()))?;

    if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(PackError::InvalidChecksum(format!(
            "expected a 64 character SHA-256 digest, got `{digest}`"
        )));
    }

    Ok(digest)
}

/// Verify the SHA256 checksum of a file
fn verify_sha256(file_path: &std::path::Path, expected_checksum: &str) -> PackResult<()> {
    let file_contents = fs::read(file_path).map_err(|_| PackError::ReadFailed(file_path.into()))?;

    let mut hasher = Sha256::new();
    hasher.update(&file_contents);
    let calculated_checksum = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    log::debug!(
        "Calculated {} checksum: {calculated_checksum}",
        file_path.display()
    );

    if !calculated_checksum.eq_ignore_ascii_case(expected_checksum) {
        return Err(PackError::ChecksumFailed {
            expected: expected_checksum.to_string(),
            got: calculated_checksum,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn parses_standard_sha256sum_files() {
        assert_eq!(
            parse_sha256sum(&format!("{DIGEST}  geoip.dat\n")).unwrap(),
            DIGEST
        );
        assert_eq!(parse_sha256sum(&format!("{DIGEST}\n")).unwrap(), DIGEST);
        assert_eq!(
            parse_sha256sum(&format!("{}\tgeoip.dat\n", DIGEST.to_uppercase())).unwrap(),
            DIGEST.to_uppercase()
        );
    }

    #[test]
    fn rejects_malformed_checksums() {
        assert!(matches!(
            parse_sha256sum(""),
            Err(PackError::InvalidChecksum(_))
        ));
        assert!(matches!(
            parse_sha256sum("not-a-digest  geoip.dat"),
            Err(PackError::InvalidChecksum(_))
        ));
        assert!(matches!(
            parse_sha256sum(&"0".repeat(63)),
            Err(PackError::InvalidChecksum(_))
        ));
    }
}
