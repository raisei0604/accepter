#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod config;
mod lcu;
mod status;
mod watcher;

use std::sync::{Arc, Mutex};

extern crate native_windows_gui as nwg;

use app::App;
use {config::Config, status::Status};

fn main() {
    let config = Arc::new(Mutex::new(Config::load()));
    let status = Arc::new(Mutex::new(Status::default()));

    App::build(config, status);
}
