#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod config;
mod lcu;
mod status;
mod watcher;

use std::sync::{Arc, Mutex, atomic::AtomicBool};

use eframe::egui;

use {app::App, config::Config, status::Status};

fn main() -> eframe::Result {
    let config = Config::load();
    let auto_accept = Arc::new(AtomicBool::new(config.auto_accept));

    let status = Arc::new(Mutex::new(Status::default()));
    watcher::start(Arc::clone(&status), Arc::clone(&auto_accept));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([200.0, 120.0])
            .with_decorations(false),

        ..Default::default()
    };

    eframe::run_native(
        "LOL Auto Accepter",
        options,
        Box::new(|_cc| Ok(Box::new(App::new(config, status, auto_accept)))),
    )
}
