use reqwest::{Client, header::USER_AGENT};
use std::path::Path;
use tokio::{fs, io::AsyncWriteExt};

use crate::config;
use crate::core::hash::HashVerifier;
use crate::core::logger::Logger;

#[derive(Debug)]
pub enum DownloadError {
    Retryable(anyhow::Error),
    Fatal(anyhow::Error),
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Retryable(err) => write!(f, "{err:#}"),
            Self::Fatal(err) => write!(f, "{err:#}"),
        }
    }
}

impl std::error::Error for DownloadError {}

fn requires_mld_key(host: &str) -> bool {
    config::MULDERLOAD_CDN.contains(&host) || config::MULDERLOAD_REDIRECT.contains(&host)
}

pub async fn download(
    client: &Client,
    url: &str,
    destination: &Path,
    prefixed_hash: &str,
    logger: &Logger,
) -> std::result::Result<(), DownloadError> {
    logger.info(format!("Begin download of url: {}", url));

    // Initialize HashVerifier
    let mut verifier = HashVerifier::new(prefixed_hash).map_err(|err| DownloadError::Fatal(err.into()))?;

    // Configure User-Agent
    let mut request = client.get(url).header(USER_AGENT, "MulderLoad");

    // Configure Mld-Key
    if reqwest::Url::parse(url).ok().and_then(|url| url.host_str().map(requires_mld_key)).unwrap_or(false) {
        let mld_key = std::env::var("MLD_KEY").map_err(|err| {
            DownloadError::Retryable(anyhow::Error::from(err).context("MLD_KEY environment variable is not set"))
        })?;

        request = request.header("Mld-Key", mld_key);
    }

    // Create parent directory if it doesn't exist
    if let Some(parent) = destination.parent() {
        logger.debug(format!("Create directory: {}", parent.display()));
        fs::create_dir_all(parent).await.map_err(|err| {
            DownloadError::Fatal(anyhow::Error::from(err).context("Failed to create destination directory"))
        })?;
    }

    // Start download
    let mut response = request
        .send()
        .await
        .map_err(|err| DownloadError::Retryable(anyhow::Error::from(err).context("Download request failed")))?
        .error_for_status()
        .map_err(|err| {
            DownloadError::Retryable(anyhow::Error::from(err).context("Download returned an unsuccessful HTTP status"))
        })?;

    // Create file (overwrite if already exists)
    logger.debug(format!("Create file: {}", destination.display()));
    let mut file = fs::File::create(destination)
        .await
        .map_err(|err| DownloadError::Fatal(anyhow::Error::from(err).context("Failed to create destination file")))?;

    // Download, write chunks and update hash
    let result: std::result::Result<(), DownloadError> = async {
        while let Some(chunk) = response.chunk().await.map_err(|err| {
            DownloadError::Retryable(anyhow::Error::from(err).context("Failed to read download response"))
        })? {
            file.write_all(&chunk).await.map_err(|err| {
                DownloadError::Fatal(anyhow::Error::from(err).context("Failed to write destination file"))
            })?;

            verifier.update(&chunk);
        }

        file.flush().await.map_err(|err| {
            DownloadError::Fatal(anyhow::Error::from(err).context("Failed to flush destination file"))
        })?;

        verifier.verify().map_err(|err| {
            DownloadError::Retryable(anyhow::Error::from(err).context("Downloaded file hash verification failed"))
        })?;

        Ok(())
    }
    .await;

    // Close file
    drop(file);

    // Delete file on failure (ignore deletion error)
    if result.is_err() {
        logger.debug(format!("Delete invalid file: {}", destination.display()));
        let _ = fs::remove_file(destination).await;
    }

    result
}
