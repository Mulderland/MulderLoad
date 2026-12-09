use anyhow::{Context, Result};
use reqwest::Client;
use std::path::PathBuf;

use crate::core::parallel_download::{DownloadTask, parallel_download};

const SEVEN_ZIP_VERSION: &str = "v26.06";

fn get_7z_folder() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("Unable to determine local data directory")?
        .join("mulderload")
        .join("tools")
        .join("7z")
        .join(SEVEN_ZIP_VERSION))
}

async fn get_7z_path(client: &Client) -> Result<PathBuf> {
    let folder = get_7z_folder()?;

    #[cfg(target_os = "windows")]
    {
        let exe_path = folder.join("7z.exe");
        let dll_path = folder.join("7z.dll");

        let downloads = vec![
            DownloadTask {
                urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z-v26.02-unpack/7z.exe".to_string()],
                destination: exe_path.clone(),
                prefixed_hash: "sha256:83967f1b02b43c4efeda302795722c809e0e81b8307de73558d10484d5676a7d".to_string(),
            },
            DownloadTask {
                urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z-v26.02-unpack/7z.dll".to_string()],
                destination: dll_path.clone(),
                prefixed_hash: "sha256:69fd4df057985c40e510e2fac182881c7f85e90aa13ec703f763a8fdb2ce61f8".to_string(),
            },
        ];

        parallel_download(client, downloads).await?;
        Ok(exe_path)
    }

    #[cfg(target_os = "linux")]
    {
        let exe_path = folder.join("7zzs");

        let downloads = vec![DownloadTask {
            urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z2606-linux-x64-unpack/7zzs".to_string()],
            destination: exe_path.clone(),
            prefixed_hash: "sha256:0b58a64e71ebdf53751cd954cad1cc552c6a11ef51336bee6acafbdc54c28c1f".to_string(),
        }];

        parallel_download(client, downloads).await?;
        Ok(exe_path)
    }
}
