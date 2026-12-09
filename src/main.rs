#![cfg_attr(not(test), windows_subsystem = "windows")]

extern crate libui;
use libui::controls::*;
use libui::prelude::*;
use reqwest::Client;
use std::path::PathBuf;
use std::thread;

mod config;
mod core;

use crate::core::extract::extract;
use crate::core::parallel_download::{DownloadTask, parallel_download};

fn main() {
    let ui = UI::init().expect("Failed to initialize UI");

    let mut window = create_main_window(&ui);

    window.show();
    ui.main();
}

fn create_main_window(ui: &UI) -> Window {
    let mut window = Window::new(ui, "Download Test", 300, 200, WindowType::NoMenubar);

    let mut container = VerticalBox::new();

    container.append(Label::new("Parallel Download Test"), LayoutStrategy::Compact);

    let mut download_button = Button::new("Télécharger 6 fichiers");
    let mut extract_button = Button::new("Extract Grim CZ");

    download_button.on_clicked(move |_| {
        thread::spawn(|| {
            println!("Starting downloads...");

            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to create Tokio runtime");

            runtime.block_on(async {
                let client = Client::new();

                std::fs::create_dir_all("downloads").expect("Failed to create downloads directory");

                let downloads = vec![
                    DownloadTask {
                        urls: vec![
                            "https://github.com/AM2R-Community-Developers/AM2RLauncher/releases/download/2.3.0/AM2RLauncher_2.3.0_win_DownloadMe.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/AM2RLauncher.zip"),
                        prefixed_hash: "sha1:0fd83bd8c337b74e9e4e6e0af82cbc8bdcb639f5".into(),
                    },
                    DownloadTask {
                        urls: vec![
                            "https://server.c-otto.de/__baphometsfluch/bs25setup.zip".into(),
                            "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/base/bs25setup.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/bs25setup.zip"),
                        prefixed_hash: "sha1:d23601a4991ded4b15999f127accbfed7be93a83".into(),
                    },
                    DownloadTask {
                        urls: vec![
                            "http://baphometsfluch25.de/downloads/sonstiges/BS25_patch000_multilingual.zip".into(),
                            "https://cdn.mulderload.eu/games/broken-sword-25-the-return-of-the-templars/update/BS25_patch000_multilingual.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/BS25_patch000_multilingual.zip"),
                        prefixed_hash: "sha1:3ccc20cb9d4277c9530eed88a114128863f0e070".into(),
                    },
                    DownloadTask {
                        urls: vec![
                            "https://cdn.mulderload.eu/games/condemned-2-bloodshot/condemned2recompV0.5.1_windows.zip".into(),
                            "https://github.com/psxrestore/Condemned2Recomp/releases/download/0.5.1/condemned2recompV0.5.1_windows.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/condemned2recompV0.5.1_windows.zip"),
                        prefixed_hash: "sha256:87812b1475435296e95240a54e4e462e5abba9124c8c3234275bbddb19c8be74".into(),
                    },
                    DownloadTask {
                        urls: vec![
                            "https://github.com/XboxDev/extract-xiso/releases/download/build-202609111233/extract-xiso-Win64_Release.zip".into(),
                            "https://cdn.mulderload.eu/dependencies/extract-xiso/build-202609111233/extract-xiso-Win64_Release.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/extract-xiso-Win64_Release.zip"),
                        prefixed_hash: "sha256:fc891dfa72f08e3838a2f8b7ec34a8e4d61678da1cc8fee879677f00bf114ce3".into(),
                    },
                    DownloadTask {
                        urls: vec![
                            "https://github.com/PhantomGamers/SUWSF/releases/download/2.3.0/SUWSF-x64.zip".into(),
                        ],
                        destination: PathBuf::from("downloads/SUWSF-x64.zip"),
                        prefixed_hash: "sha256:2f0831cba476f014819282e92b870156dbf964c8cc6d6412cd68040bee1612a0".into(),
                    },
                ];

                match parallel_download(&client, downloads).await {
                    Ok(()) => println!("All downloads completed!"),
                    Err(error) => eprintln!("Download error: {error:?}"),
                }

            });
        });
    });

    extract_button.on_clicked(move |_| {
        thread::spawn(|| {
            println!("Starting GrimCZ extraction...");

            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("Failed to create Tokio runtime");

            runtime.block_on(async {
                let client = Client::new();

                match extract(
                    &client,
                    PathBuf::from("downloads/Grim Fandango Remastered cz v1.02.exe"),
                    PathBuf::from("extracts/grim_cz"),
                )
                .await
                {
                    Ok(()) => println!("AM2R extraction completed!"),
                    Err(error) => eprintln!("Extraction error: {error:?}"),
                }
            });
        });
    });

    container.append(download_button, LayoutStrategy::Compact);
    container.append(extract_button, LayoutStrategy::Compact);

    window.set_child(container);

    window
}
