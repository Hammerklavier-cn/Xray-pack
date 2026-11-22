use std::{path::Path, time::Duration};

use futures::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio::runtime::Runtime;

use crate::errors::{PackError, PackResult};

pub mod geodat;
pub mod v2ray_extra;
pub mod wintun;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(600);
const MAX_ATTEMPTS: usize = 3;

fn client() -> PackResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("xray-pack/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(PackError::from)
}

async fn download_file_once(url: &str, dest: &Path) -> PackResult<()> {
    let response = client()?.get(url).send().await?.error_for_status()?;

    log::debug!("Successfully connected to {url}");
    let expected_length = response.content_length();

    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|_| PackError::CreateFailed(dest.to_path_buf()))?;
    let mut stream = response.bytes_stream();
    let mut written = 0_u64;

    let result = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            written += chunk.len() as u64;
        }

        file.flush().await?;
        Ok::<(), PackError>(())
    }
    .await;

    if let Err(error) = result {
        // Do not leave a truncated file behind for the caller to package.
        drop(file);
        let _ = tokio::fs::remove_file(dest).await;
        return Err(error);
    }

    if let Some(expected) = expected_length.filter(|expected| written != *expected) {
        let _ = tokio::fs::remove_file(dest).await;
        return Err(PackError::IncompleteDownload {
            url: url.to_string(),
            expected,
            got: written,
        });
    }

    Ok(())
}

/// Asynchronous version of download function
pub async fn download_file_async(url: impl AsRef<str>, dest: impl AsRef<Path>) -> PackResult<()> {
    let url = url.as_ref();
    let dest = dest.as_ref();

    for attempt in 1..=MAX_ATTEMPTS {
        match download_file_once(url, dest).await {
            Ok(()) => return Ok(()),
            Err(error) if attempt == MAX_ATTEMPTS => return Err(error),
            Err(error) => {
                log::warn!("Download of {url} failed (attempt {attempt}/{MAX_ATTEMPTS}): {error}");
                tokio::time::sleep(Duration::from_secs(2 * attempt as u64)).await;
            }
        }
    }

    unreachable!("the retry loop always returns")
}

/// Download a file from the given URL to the specified destination.
pub fn download_file(url: impl AsRef<str>, dest: impl AsRef<Path>) -> PackResult<()> {
    // Create a new runtime for executing async code
    let rt = Runtime::new()?;

    // Block on the async download function
    rt.block_on(download_file_async(url, dest))
}

async fn download_file_content_once(url: &str) -> PackResult<String> {
    let response = client()?.get(url).send().await?.error_for_status()?;

    log::debug!("Successfully connected to {url}");
    Ok(response.text().await?)
}

/// Download a file and get its content as a String.
///
/// Async version of `download_file_content`.
pub async fn download_file_content_async(url: impl AsRef<str>) -> PackResult<String> {
    let url = url.as_ref();

    for attempt in 1..=MAX_ATTEMPTS {
        match download_file_content_once(url).await {
            Ok(content) => return Ok(content),
            Err(error) if attempt == MAX_ATTEMPTS => return Err(error),
            Err(error) => {
                log::warn!("Download of {url} failed (attempt {attempt}/{MAX_ATTEMPTS}): {error}");
                tokio::time::sleep(Duration::from_secs(2 * attempt as u64)).await;
            }
        }
    }

    unreachable!("the retry loop always returns")
}

/// Download a file and get its content as a String.
pub fn download_file_content(url: impl AsRef<str>) -> PackResult<String> {
    // Create a new runtime for executing async code
    let rt = Runtime::new()?;

    // Block on the async download function
    rt.block_on(download_file_content_async(url))
}
