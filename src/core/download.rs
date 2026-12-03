use anyhow::{Context, Result};
use reqwest::{Client, header::USER_AGENT};
use std::path::Path;
use tokio::{fs, io::AsyncWriteExt};

use crate::core::hash::HashVerifier;

const MULDERLOAD_CDN: &[&str] = &["cdn.mulderload.eu", "cdn.de.mulderload.eu"];

pub const MULDERLOAD_REDIRECT: &[&str] =
    &["redirect.mulderland.com", "redirect.mulderload.eu", "redirect.de.mulderload.eu"];

fn is_mulderload_server(host: &str) -> bool {
    MULDERLOAD_CDN.contains(&host) || MULDERLOAD_REDIRECT.contains(&host)
}

pub async fn download(client: &Client, url: &str, destination: &Path, prefixed_hash: &str) -> Result<()> {
    // Initialize HashVerifier
    let mut verifier = HashVerifier::new(prefixed_hash)?;

    // Configure User-Agent
    let mut request = client.get(url).header(USER_AGENT, "MulderLoad");

    // Configure Mld-Key
    if reqwest::Url::parse(url).ok().and_then(|url| url.host_str().map(is_mulderload_server)).unwrap_or(false) {
        let mld_key = std::env::var("MLD_KEY").context("MLD_KEY environment variable is not set")?;
        request = request.header("Mld-Key", mld_key);
    }

    // Start download
    let mut response = request
        .send()
        .await
        .context("Download request failed")?
        .error_for_status()
        .context("Download returned an unsuccessful HTTP status")?;

    // Create file (overwrite if already exists)
    let mut file = fs::File::create(destination).await.context("Failed to create destination file")?;

    // Loop to write chunks & update HashVerifier
    let result: Result<()> = async {
        while let Some(chunk) = response.chunk().await? {
            file.write_all(&chunk).await?;
            verifier.update(&chunk);
        }

        file.flush().await?;

        verifier.verify()
    }
    .await;

    // Close file
    drop(file);

    // Delete file on failure
    if result.is_err() {
        let _ = fs::remove_file(destination).await;
    }

    result
}
