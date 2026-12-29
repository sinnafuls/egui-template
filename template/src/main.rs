#![windows_subsystem = "windows"]

mod app;
mod pages;

use egui_kit::{eframe, shell};

fn main() -> eframe::Result {
    let options = shell::native_options("Template", include_str!("../assets/app-icon.svg"));
    let start: eframe::AppCreator<'_> = Box::new(|creation| Ok(Box::new(app::App::new(creation))));
    eframe::run_native("template", options, start)
}
