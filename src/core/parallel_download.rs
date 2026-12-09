use anyhow::Result;
use futures_util::stream::{self, StreamExt};
use reqwest::Client;
use std::path::PathBuf;

use crate::core::{
    download::DownloadError, implicit_mirrors::add_implicit_mirrors, logger::Logger, mirrors_download::mirrors_download,
};

pub const MAX_PARALLEL_DOWNLOADS: usize = 4;

pub struct DownloadTask {
    pub urls: Vec<String>,
    pub destination: PathBuf,
    pub prefixed_hash: String,
}

pub async fn parallel_download(
    client: &Client,
    downloads: Vec<DownloadTask>,
    logger: &Logger,
) -> Result<(), DownloadError> {
    let results = stream::iter(downloads)
        .map(|download| async move {
            let urls = add_implicit_mirrors(&download.urls);
            mirrors_download(
                client,
                &urls.iter().map(String::as_str).collect::<Vec<_>>(),
                &download.destination,
                &download.prefixed_hash,
                logger,
            )
            .await
        })
        .buffer_unordered(MAX_PARALLEL_DOWNLOADS)
        .collect::<Vec<_>>()
        .await;

    // Propagate the first encountered error.
    for result in results {
        result?;
    }

    Ok(())
}
