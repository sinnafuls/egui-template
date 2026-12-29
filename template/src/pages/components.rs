//! Every component of the kit, to look at and copy from.

use egui_kit::egui::{self, Rect, Sense, Ui, vec2};
use egui_kit::extra::{badge, keys, number, progress, segmented, slider};
use egui_kit::icons::{self, Icon};
use egui_kit::theme::{self, Type};
use egui_kit::toasts::Toast;
use egui_kit::widgets::{
    self, Button, Item, Status, Tone, checkbox, flag, menu_item, optional, radio, section,
    setting_row,
};

use crate::app::{Action, App, Page};

pub struct State {
    on: bool,
    limit: Option<u32>,
    choice: usize,
    text: String,
    tab: usize,
    busy: bool,
    amount: f64,
    part: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            on: true,
            limit: Some(20),
            choice: 0,
            text: String::new(),
            tab: 0,
            busy: false,
            amount: 48.0,
            part: 0.6,
        }
    }
}

const NAMES: [&str; 3] = ["First", "Second", "Third"];

pub fn show(app: &mut App, ui: &mut Ui) {
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            egui::Frame::new().inner_margin(16).show(ui, |ui| {
                ui.set_width(ui.available_width().min(720.0));
                content(app, ui);
            });
        });
}

fn heading(ui: &mut Ui, words: &str) {
    ui.add_space(14.0);
    ui.label(Type::Page.text(words));
    ui.add_space(2.0);
}

fn content(app: &mut App, ui: &mut Ui) {
    let state = &mut app.components;
    let p = widgets::palette(ui);

    ui.label(Type::Page.text("Buttons"));
    ui.horizontal_wrapped(|ui| {
        ui.add(Button::new("Primary").primary());
        ui.add(Button::new("Normal"));
        ui.add(Button::new("With icon").icon(Icon::Plus));
        ui.add(Button::new("Quiet").quiet());
        ui.add(Button::new("Danger").danger());
        ui.add(Button::new("Disabled").enabled(false));
        ui.add(Button::only(Icon::Settings, "Only an icon"));
        let busy = Button::new("Press to work").icon(Icon::Refresh);
        if ui.add(busy.busy(state.busy)).clicked() {
            state.busy = true;
        }
    });

    heading(ui, "Toasts");
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new("Success")).clicked() {
            app.toasts.success("Saved.", "This goes away by itself.");
        }
        if ui.add(Button::new("Warning")).clicked() {
            app.toasts
                .warn("Nearly full.", "This stays until dismissed.");
        }
        if ui.add(Button::new("With a button")).clicked() {
            let toast = Toast::new(Tone::Error, "Could not start.", "Check the settings.");
            app.toasts
                .push(toast.action("Open settings", Action::Open(Page::Settings)));
        }
    });

    heading(ui, "Settings rows");
    section(ui, "", |ui| {
        flag(ui, "A switch", "What it does, in one line.", &mut state.on);
        optional(
            ui,
            ("A switch with a number", ""),
            &mut state.limit,
            20,
            1..=100,
            " items",
        );
        setting_row(ui, "A drop-down", "", |ui, _| {
            widgets::select(ui, "A drop-down", NAMES[state.choice], Some(140.0), |ui| {
                for (at, name) in NAMES.iter().enumerate() {
                    if menu_item(ui, Item::new(name)).clicked() {
                        state.choice = at;
                    }
                }
            });
        });
        setting_row(ui, "A text field", "", |ui, label| {
            let edit = egui::TextEdit::singleline(&mut state.text)
                .hint_text("Type here")
                .desired_width(180.0);
            widgets::field(ui, edit).labelled_by(label);
        });
    });

    heading(ui, "Choices");
    checkbox(ui, &mut state.on, "A check box");
    for (at, name) in NAMES.iter().enumerate() {
        radio(ui, &mut state.choice, at, name);
    }
    let tabs = [(0, "One tab"), (1, "Another tab")];
    widgets::tabs(ui, &mut state.tab, &tabs);

    ui.add_space(4.0);
    let sizes = [(0, "Small"), (1, "Medium"), (2, "Large")];
    segmented(ui, &mut state.choice, &sizes);

    heading(ui, "Numbers");
    ui.horizontal(|ui| {
        number(ui, "Amount", &mut state.amount, 0.0..=10_000.0, 1, " ms");
        slider(ui, "Part", &mut state.part, 0.0..=1.0, 180.0);
        progress(ui, "Progress", Some(state.part), 140.0);
        progress(ui, "Working", None, 140.0);
    });

    heading(ui, "Badges and keys");
    ui.horizontal(|ui| {
        badge(ui, "New", Tone::Success);
        badge(ui, "Beta", Tone::Warning);
        badge(ui, "12", Tone::Muted);
        keys(ui, &["Ctrl", "K"]);
    });

    heading(ui, "Status and notices");
    ui.horizontal_wrapped(|ui| {
        for (icon, words, tone) in [
            (Icon::OkCircle, "Success", Tone::Success),
            (Icon::Warn, "Warning", Tone::Warning),
            (Icon::Error, "Error", Tone::Error),
            (Icon::Clock, "Muted", Tone::Muted),
        ] {
            Status::new(icon, words, tone).show(ui);
        }
    });
    widgets::notice(
        ui,
        Tone::Warning,
        "A notice",
        "Stays in the page.",
        false,
        |ui| {
            ui.add(Button::new("Fix it"));
        },
    );
    widgets::working(ui, "Working\u{2026}");

    heading(ui, "Type");
    for (style, name) in [
        (Type::FirstRun, "FirstRun, 20 semibold"),
        (Type::Dialog, "Dialog, 15 semibold"),
        (Type::Page, "Page, 14 semibold"),
        (Type::Strong, "Strong, 13 medium"),
        (Type::Body, "Body, 13 regular"),
        (Type::Secondary, "Secondary, 12 regular"),
    ] {
        ui.label(style.text(name));
    }

    heading(ui, "Colours");
    ui.horizontal_wrapped(|ui| {
        for (name, colour) in [
            ("background", p.background),
            ("surface", p.surface),
            ("hover", p.hover),
            ("raised", p.raised),
            ("selected", p.selected),
            ("border", p.border),
            ("text3", p.text3),
            ("text2", p.text2),
            ("text", p.text),
            ("accent", p.accent),
            ("success", p.success),
            ("warning", p.warning),
            ("error", p.error),
        ] {
            let (rect, _) = ui.allocate_exact_size(vec2(82.0, 50.0), Sense::hover());
            let swatch = Rect::from_min_size(rect.min, vec2(82.0, 30.0));
            let line = egui::Stroke::new(1.0, p.border);
            let inside = egui::StrokeKind::Inside;
            ui.painter()
                .rect(swatch, theme::RADIUS_CONTROL, colour, line, inside);
            let at = rect.left_bottom();
            let font = Type::Secondary.font();
            ui.painter()
                .text(at, egui::Align2::LEFT_BOTTOM, name, font, p.text3);
        }
    });

    heading(ui, "Icons");
    ui.horizontal_wrapped(|ui| {
        for &icon in Icon::ALL {
            let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            icons::paint(ui.painter(), icon, rect.center(), theme::ICON, p.text2);
            response.on_hover_text(format!("{icon:?}"));
        }
    });
}
