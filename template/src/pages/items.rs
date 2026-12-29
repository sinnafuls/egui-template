//! A list with search, a side panel for the selected row and a bar of actions:
//! the layout most pages need.

use egui_kit::egui::{self, Align2, Ui, vec2};
use egui_kit::icons::Icon;
use egui_kit::theme::{self, Type};
use egui_kit::widgets::{self, Button, Item, Status, Tone, Width};

use crate::app::{Action, App};

pub struct Entry {
    pub name: String,
    pub running: bool,
    pub size: u32,
}

pub struct State {
    all: Vec<Entry>,
    pub selected: Option<usize>,
    search: String,
}

impl Default for State {
    fn default() -> Self {
        let entry = |n: u32| Entry {
            name: format!("Example item {n}"),
            running: n % 3 == 1,
            size: n * 37 % 100,
        };
        Self {
            all: (1..=40).map(entry).collect(),
            selected: Some(0),
            search: String::new(),
        }
    }
}

impl State {
    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn current(&self) -> Option<&Entry> {
        self.all.get(self.selected?)
    }

    pub fn name(&self, at: usize) -> &str {
        self.all.get(at).map_or("", |entry| &entry.name)
    }

    pub fn add(&mut self, name: &str) {
        self.all.push(Entry {
            name: name.to_owned(),
            running: false,
            size: 0,
        });
        self.selected = Some(self.all.len() - 1);
        self.search.clear();
    }

    pub fn remove(&mut self, at: usize) {
        if at < self.all.len() {
            self.all.remove(at);
        }
        self.selected = None;
    }
}

const COLUMNS: [(&str, Width, bool); 4] = [
    ("", Width::Fixed(8.0), false),
    ("Name", Width::Share(1.0), false),
    ("Status", Width::Fixed(130.0), false),
    ("Size", Width::Fixed(80.0), true),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = widgets::palette(ui);
    let mut act = None;
    let bar = egui::Frame::new()
        .fill(p.surface)
        .inner_margin(egui::Margin::symmetric(16, 0));
    // Toasts stay above the bar.
    app.toasts.foot = theme::ACTION_BAR;
    egui::Panel::bottom("actions")
        .exact_size(theme::ACTION_BAR)
        .resizable(false)
        .frame(bar)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let words = match app.items.current() {
                    Some(entry) => entry.name.clone(),
                    None => "Nothing selected".to_owned(),
                };
                ui.label(Type::Body.text(words).color(p.text2));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let any = app.items.selected.is_some();
                    let start = Button::new("Start").icon(Icon::Play).primary().enabled(any);
                    if ui.add(start).clicked() {
                        toggle(app);
                    }
                });
            });
        });
    if !app.narrow() {
        let frame = egui::Frame::new().inner_margin(16);
        egui::Panel::right("details")
            .exact_size(theme::SIDE_PANEL)
            .resizable(false)
            .frame(frame)
            .show(ui, |ui| details(app, ui, &mut act));
    }
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 12));
    egui::CentralPanel::default()
        .frame(frame)
        .show(ui, |ui| table(app, ui, &mut act));
    if let Some(action) = act {
        app.act(action);
    }
}

fn toggle(app: &mut App) {
    let state = &mut app.items;
    let Some(entry) = state.selected.and_then(|at| state.all.get_mut(at)) else {
        return;
    };
    if std::mem::replace(&mut entry.running, true) {
        app.toasts.warn("Already running.", &entry.name);
    } else {
        app.toasts.success("Started.", &entry.name);
    }
}

fn details(app: &App, ui: &mut Ui, act: &mut Option<Action>) {
    let Some(entry) = app.items.current() else {
        widgets::hint(ui, "Select an item to see it here.");
        return;
    };
    widgets::dialog_title(ui, &entry.name);
    status(entry).show(ui);
    ui.add_space(8.0);
    widgets::text(ui, "Details of the selected row go here.");
    ui.add_space(8.0);
    let remove = Button::new("Remove item\u{2026}")
        .icon(Icon::Trash)
        .danger();
    if ui.add(remove).clicked() {
        *act = Some(Action::AskRemove);
    }
}

fn status(entry: &Entry) -> Status {
    if entry.running {
        Status::new(Icon::OkCircle, "Running", Tone::Success)
    } else {
        Status::new(Icon::Pause, "Stopped", Tone::Muted)
    }
}

fn table(app: &mut App, ui: &mut Ui, act: &mut Option<Action>) {
    let state = &mut app.items;
    let edit = egui::TextEdit::singleline(&mut state.search)
        .hint_text("Search items")
        .desired_width(240.0);
    widgets::field(ui, edit);
    ui.add_space(4.0);
    let wanted = state.search.trim().to_lowercase();
    let matches = |entry: &Entry| entry.name.to_lowercase().contains(&wanted);
    let shown: Vec<usize> = (0..state.all.len())
        .filter(|&at| matches(&state.all[at]))
        .collect();
    if shown.is_empty() {
        widgets::hint(ui, "Nothing matches.");
        return;
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    widgets::table_header(ui, &COLUMNS);
    let p = widgets::palette(ui);
    let widths = COLUMNS.map(|column| column.1);
    // Only the rows on screen are drawn, so thousands cost nothing.
    egui::ScrollArea::vertical().auto_shrink(false).show_rows(
        ui,
        theme::TABLE_ROW,
        shown.len(),
        |ui, rows| {
            for &at in &shown[rows] {
                let entry = &state.all[at];
                let row = widgets::table_row(ui, &entry.name, state.selected == Some(at));
                let cells = widgets::columns(row.rect, &widths);
                let name = cells[1].left_center();
                let room = cells[1].width() - 8.0;
                let left = Align2::LEFT_CENTER;
                let painter = ui.painter();
                widgets::line(painter, name, left, room, &entry.name, Type::Strong, p.text);
                status(entry).paint(ui, cells[2]);
                let end = cells[3].right_center() - vec2(8.0, 0.0);
                let size = format!("{} MB", entry.size);
                let right = Align2::RIGHT_CENTER;
                widgets::line(ui.painter(), end, right, 64.0, &size, Type::Body, p.text2);
                if row.clicked() || row.secondary_clicked() {
                    state.selected = Some(at);
                }
                egui::Popup::context_menu(&row).show(|ui| {
                    let remove = Item::new("Remove\u{2026}").icon(Icon::Trash).danger();
                    if widgets::menu_item(ui, remove).clicked() {
                        *act = Some(Action::AskRemove);
                    }
                });
            }
        },
    );
}
