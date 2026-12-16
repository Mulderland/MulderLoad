use std::io;
use std::path::PathBuf;

use crate::system::os_detect::get_arch;

pub fn find_wine() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let steam_dir = steamlocate::locate()?;

    let app_ids: &[u32] = match get_arch() {
        "aarch64" => &[
            4427310, // Proton Experimental ARM
            4628740, // Proton 11 ARM
        ],
        _ => &[
            1493710, // Proton Experimental
            4628710, // Proton 11
        ],
    };

    for app_id in app_ids {
        if let Some((app, library)) = steam_dir.find_app(*app_id)? {
            let proton_dir = library.resolve_app_dir(&app);
            let wine_path = proton_dir.join("files/bin/wine");

            if wine_path.is_file() {
                return Ok(wine_path);
            }
        }
    }

    Err(Box::new(io::Error::new(io::ErrorKind::NotFound, "No compatible Proton installation found")))
}
