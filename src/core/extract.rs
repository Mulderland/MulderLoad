use anyhow::{Context, Result};
use reqwest::Client;
use std::path::{Path, PathBuf};
use tokio::process::Command;

use crate::core::logger::Logger;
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

pub async fn extract(
    client: &Client,
    archive: impl AsRef<Path>,
    extract_to: impl AsRef<Path>,
    logger: &Logger,
) -> Result<()> {
    let archive = archive.as_ref();
    let extract_to = extract_to.as_ref();
    logger.info(format!("Begin extraction of archive: {}", archive.display()));

    logger.debug(format!("Create directory: {}", extract_to.display()));
    tokio::fs::create_dir_all(extract_to).await.context("Unable to create extraction directory")?;

    let exe_path = get_7z_path(client, logger).await.context("Unable to obtain 7-Zip executable path")?;
    logger.debug(format!("7z executable: {}", exe_path.display()));

    let output = Command::new(exe_path)
        .arg("x")
        .arg(archive)
        .arg(format!("-o{}", extract_to.display()))
        .arg("-y")
        .output()
        .await
        .context("Failed to execute 7-Zip")?;

    // Get stdout & stderr
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    for line in stdout.lines() {
        logger.stdout(line);
    }
    for line in stderr.lines() {
        logger.stderr(line);
    }

    if !output.status.success() {
        logger.error(format!("7-Zip failed with exit code: {}", output.status.code().unwrap_or(-1)));

        anyhow::bail!("7-Zip failed with exit code: {}", output.status.code().unwrap_or(-1));
    }

    logger.success("Extraction completed successfully!");

    Ok(())
}

async fn get_7z_path(client: &Client, logger: &Logger) -> Result<PathBuf> {
    let folder = get_7z_folder()?;

    #[cfg(target_os = "windows")]
    {
        let exe_path = folder.join("7z.exe");
        let dll_path = folder.join("7z.dll");

        let mut downloads = Vec::new();

        if !dll_path.is_file() {
            logger.download("7z.dll not found");
            downloads.push(DownloadTask {
                urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z-v26.02-unpack/7z.dll".to_string()],
                destination: dll_path.clone(),
                prefixed_hash: "sha256:69fd4df057985c40e510e2fac182881c7f85e90aa13ec703f763a8fdb2ce61f8".to_string(),
            });
        }

        if !exe_path.is_file() {
            logger.download("7z.exe not found");
            downloads.push(DownloadTask {
                urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z-v26.02-unpack/7z.exe".to_string()],
                destination: exe_path.clone(),
                prefixed_hash: "sha256:83967f1b02b43c4efeda302795722c809e0e81b8307de73558d10484d5676a7d".to_string(),
            });
        }

        if !downloads.is_empty() {
            logger.download("Downloading 7-Zip");
            parallel_download(client, downloads).await?;
        }

        Ok(exe_path)
    }

    #[cfg(target_os = "linux")]
    {
        let exe_path = folder.join("7zzs");

        let mut downloads = Vec::new();

        if !exe_path.is_file() {
            logger.info("7zss not found.");
            downloads.push(DownloadTask {
                urls: vec!["https://cdn.mulderload.eu/dependencies/7z/7z2606-linux-x64-unpack/7zzs".to_string()],
                destination: exe_path.clone(),
                prefixed_hash: "sha256:0b58a64e71ebdf53751cd954cad1cc552c6a11ef51336bee6acafbdc54c28c1f".to_string(),
            });
        }

        if !downloads.is_empty() {
            logger.debug("Downloading 7-Zip");
            parallel_download(client, downloads, logger).await?;
        }

        set_executable(exe_path.clone()).await.context("Failed to set executable permissions")?;

        Ok(exe_path)
    }
}

// Todo move somewhere else
#[cfg(unix)]
pub async fn set_executable(path: impl AsRef<Path>) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let path = path.as_ref();

    let mut permissions = tokio::fs::metadata(path).await.context("Failed to get file metadata")?.permissions();
    permissions.set_mode(permissions.mode() | 0o111);
    tokio::fs::set_permissions(path, permissions).await.context("Failed to set executable permissions")?;

    Ok(())
}

#[cfg(not(unix))]
pub async fn set_executable(_path: impl AsRef<Path>) -> Result<()> {
    Ok(())
}
