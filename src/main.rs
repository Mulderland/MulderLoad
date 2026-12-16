#![cfg_attr(not(test), windows_subsystem = "windows")]

extern crate libui;
use libui::EventQueueWithData;
use libui::controls::*;
use libui::prelude::*;
use reqwest::Client;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::thread;

mod config;
mod core;

use crate::core::extract::extract;
use crate::core::logger::LogEntry;
use crate::core::logger::LogSource;
use crate::core::logger::Logger;
use crate::core::parallel_download::{DownloadTask, parallel_download};

fn main() {
    let ui = UI::init().expect("Failed to initialize UI");

    let (logger, receiver) = Logger::new();

    let mut window = create_main_window(&ui, logger, receiver);

    window.show();
    ui.main();
}

fn create_main_window(ui: &UI, logger: Logger, receiver: Receiver<LogEntry>) -> Window {
    let mut window = Window::new(ui, "Download Test", 300, 200, WindowType::NoMenubar);

    // --------------------------------------------------
    // Logs UI
    // --------------------------------------------------

    let mut logs_entry = MultilineEntry::new();

    // logs_entry.set_read_only(true);

    let logs_entry = Rc::new(RefCell::new(logs_entry));

    // This queue allows background threads to update
    // the UI control on the main UI thread.
    let log_queue = EventQueueWithData::new(ui, logs_entry.clone());

    // Dedicated blocking receiver thread.
    // No polling and no busy loop.
    thread::spawn(move || {
        while let Ok(message) = receiver.recv() {
            let source = match message.source {
                LogSource::Internal => String::new(),
                LogSource::Stdout => "[STDOUT] ".to_string(),
                LogSource::Stderr => "[STDERR] ".to_string(),
            };

            log_queue.queue_main(move |entry| {
                entry.borrow_mut().append(&format!(
                    "[{}] {}{}\n",
                    format!("{:?}", message.level).to_uppercase(),
                    source,
                    message.message
                ));
            });
        }
    });

    let mut container = VerticalBox::new();

    container.append(Label::new("Parallel Download Test"), LayoutStrategy::Compact);

    let mut download_button = Button::new("Télécharger 6 fichiers");
    let mut extract_button = Button::new("Extract Grim CZ");

    // --------------------------------------------------
    // Download callback
    // --------------------------------------------------

    let download_logger = logger.clone();

    download_button.on_clicked(move |_| {
        let logger = download_logger.clone();

        thread::spawn(move || {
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

                match parallel_download(&client, downloads, &logger).await {
                    Ok(()) => println!("All downloads completed!"),
                    Err(error) => eprintln!("Download error: {error:?}")
                }

            });
        });
    });

    // --------------------------------------------------
    // Extraction callback
    // --------------------------------------------------

    let extract_logger = logger.clone();

    extract_button.on_clicked(move |_| {
        let logger = extract_logger.clone();

        thread::spawn(move || {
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
                    &logger,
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
