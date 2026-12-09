use anyhow::{Context, Result};
use std::path::PathBuf;

const SEVEN_ZIP_VERSION: &str = "v26.06";

fn get_7z_folder() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("Unable to determine local data directory")?
        .join("mulderload")
        .join("tools")
        .join("7z")
        .join(SEVEN_ZIP_VERSION))
}

async fn get_7z_path() -> Result<PathBuf> {
    let folder = get_7z_folder()?;

    #[cfg(target_os = "windows")]
    let exe_path = folder.join("7z.exe");

    #[cfg(target_os = "linux")]
    let exe_path = folder.join("7zzs");

    if !exe_path.is_file() {
        anyhow::bail!("7-Zip executable not found: {}", exe_path.display());
    }

    #[cfg(target_os = "windows")]
    {
        let dll_path = folder.join("7z.dll");

        if !dll_path.is_file() {
            anyhow::bail!("7-Zip DLL not found: {}", dll_path.display());
        }
    }

    Ok(exe_path)
}
