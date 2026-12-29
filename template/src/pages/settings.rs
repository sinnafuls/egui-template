//! Settings as cards of rows. A change applies at once; there is no Save.

use egui_kit::egui::{self, Ui};
use egui_kit::theme::{self, PRESETS};
use egui_kit::widgets::{self, Item, flag, section, setting_row};

use crate::app::App;

pub struct State {
    notify: bool,
}

impl Default for State {
    fn default() -> Self {
        Self { notify: true }
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    egui::Frame::new().inner_margin(16).show(ui, |ui| {
        ui.set_width(ui.available_width().min(720.0));
        section(ui, "Appearance", |ui| {
            setting_row(ui, "Theme", "", |ui, _| {
                let current = (0..PRESETS.len()).find(|&at| theme::preset(at) == app.theme);
                let current = current.map_or("Custom", |at| PRESETS[at].0);
                widgets::select(ui, "Theme", current, Some(140.0), |ui| {
                    for (at, (name, ..)) in PRESETS.iter().enumerate() {
                        if widgets::menu_item(ui, Item::new(name)).clicked() {
                            app.theme = theme::preset(at);
                        }
                    }
                });
            });
        });
        section(ui, "General", |ui| {
            let about = "Shows a notification when an item stops.";
            flag(ui, "Notifications", about, &mut app.settings.notify);
        });
    });
}
