use crate::core::{
    download::{DownloadError, download},
    logger::Logger,
};
use reqwest::Client;
use std::path::Path;

pub async fn mirrors_download(
    client: &Client,
    urls: &[&str],
    destination: &Path,
    prefixed_hash: &str,
    logger: &Logger,
) -> Result<(), DownloadError> {
    let mut last_error = None;

    for url in urls {
        match download(client, url, destination, prefixed_hash, logger).await {
            Ok(()) => return Ok(()),
            Err(DownloadError::Retryable(err)) => {
                last_error = Some(DownloadError::Retryable(err));
            }
            Err(err @ DownloadError::Fatal(_)) => return Err(err),
        }
    }

    Err(last_error.unwrap_or_else(|| DownloadError::Fatal(anyhow::anyhow!("No download URLs provided"))))
}
