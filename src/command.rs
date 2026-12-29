//! A command palette for Ctrl+K. The app lists what it can do; the palette
//! searches it and hands the choice back.

use eframe::egui::{self, Align2, Key, Modifiers, Sense, Ui, WidgetInfo, accesskit::Role, vec2};

use crate::icons::{self, Icon};
use crate::theme::{self, Type};
use crate::widgets;

const ROW: f32 = 34.0;

/// One line of the palette. `C` is whatever tells the app what to do.
#[derive(Clone, Debug)]
pub struct Command<C> {
    pub choice: C,
    /// The heading it is listed under. Sections keep the order of the list.
    pub section: &'static str,
    pub icon: Icon,
    pub name: String,
    /// Muted, beside the name.
    pub note: String,
    /// A shortcut, at the right edge.
    pub keys: String,
}

impl<C> Command<C> {
    pub fn new(choice: C, section: &'static str, icon: Icon, name: impl Into<String>) -> Self {
        Self {
            choice,
            section,
            icon,
            name: name.into(),
            note: String::new(),
            keys: String::new(),
        }
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = keys.into();
        self
    }
}

/// How far `text` is from what was typed: a part of it beats letters spread
/// through it, and earlier beats later. `None` when a letter is missing.
fn score(query: &str, text: &str) -> Option<usize> {
    let text = text.to_lowercase();
    if let Some(at) = text.find(query) {
        return Some(at);
    }
    let mut letters = text.chars();
    let mut skipped = 0;
    for wanted in query.chars().filter(|c| !c.is_whitespace()) {
        skipped += letters.position(|have| have == wanted)? + 1;
    }
    Some(1000 + skipped)
}

/// A heading and what is listed under it.
type Section<T> = (&'static str, Vec<T>);

/// What matches, closest first within each section.
fn results<'a, C>(all: &'a [Command<C>], query: &str) -> Vec<Section<&'a Command<C>>> {
    let query = query.trim().to_lowercase();
    let mut sections: Vec<Section<(usize, &Command<C>)>> = Vec::new();
    for command in all {
        let Some(score) = score(&query, &command.name) else {
            continue;
        };
        match sections
            .iter_mut()
            .find(|(name, _)| *name == command.section)
        {
            Some((_, found)) => found.push((score, command)),
            None => sections.push((command.section, vec![(score, command)])),
        }
    }
    let sorted = sections.into_iter().map(|(name, mut found)| {
        found.sort_by_key(|(score, _)| *score);
        (
            name,
            found.into_iter().map(|(_, command)| command).collect(),
        )
    });
    sorted.collect()
}

fn row<C>(ui: &mut Ui, entry: &Command<C>, on: bool) -> egui::Response {
    let p = widgets::palette(ui);
    let size = vec2(ui.available_width(), ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &entry.name));
    if on || response.hovered() {
        let fill = if on { p.selected } else { p.hover };
        ui.painter().rect_filled(rect, theme::RADIUS_CONTROL, fill);
    }
    let y = rect.center().y;
    let at = egui::pos2(rect.left() + 18.0, y);
    icons::paint(ui.painter(), entry.icon, at, theme::ICON, p.text2);
    let end = ui.painter().text(
        egui::pos2(rect.right() - 10.0, y),
        Align2::RIGHT_CENTER,
        &entry.keys,
        Type::Secondary.font(),
        p.text3,
    );
    let name = ui
        .painter()
        .layout_no_wrap(entry.name.clone(), Type::Strong.font(), p.text);
    let room = (end.left() - rect.left() - 44.0).max(0.0);
    let taken = name.size().x.min(room);
    widgets::line(
        ui.painter(),
        egui::pos2(rect.left() + 36.0, y),
        Align2::LEFT_CENTER,
        room,
        &entry.name,
        Type::Strong,
        p.text,
    );
    if room - taken > 30.0 {
        widgets::line(
            ui.painter(),
            egui::pos2(rect.left() + 46.0 + taken, y),
            Align2::LEFT_CENTER,
            room - taken - 10.0,
            &entry.note,
            Type::Body,
            p.text3,
        );
    }
    response
}

/// Keep it while the palette is open.
#[derive(Clone, Debug, Default)]
pub struct Finder {
    pub query: String,
    cursor: usize,
    moved: bool,
}

impl Finder {
    /// The content of the dialog. Returns what was chosen.
    pub fn show<C: Clone>(&mut self, ui: &mut Ui, commands: &[Command<C>]) -> Option<C> {
        let pressed = |ui: &Ui, key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        // Before the field, which would use them.
        let down = pressed(ui, Key::ArrowDown);
        let up = pressed(ui, Key::ArrowUp);
        let enter = pressed(ui, Key::Enter);

        let edit = egui::TextEdit::singleline(&mut self.query)
            .hint_text("Search everything")
            .desired_width(f32::INFINITY);
        // The dialog would cut the focus ring off.
        ui.add_space(3.0);
        let field = widgets::field(ui, edit);
        field.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Search everything"));
        field.request_focus();
        if field.changed() {
            self.cursor = 0;
            self.moved = true;
        }

        let groups = results(commands, &self.query);
        let count: usize = groups.iter().map(|(_, entries)| entries.len()).sum();
        if count == 0 {
            widgets::hint(ui, "Nothing matches.");
            return None;
        }
        if down {
            self.cursor = (self.cursor + 1) % count;
        }
        if up {
            self.cursor = (self.cursor + count - 1) % count;
        }
        self.cursor = self.cursor.min(count - 1);
        let follow = std::mem::take(&mut self.moved) || up || down;

        let mut chosen = None;
        let height = (ui.ctx().content_rect().height() - 160.0).clamp(120.0, 420.0);
        egui::ScrollArea::vertical()
            .id_salt("palette results")
            .max_height(height)
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut at = 0;
                for (title, entries) in &groups {
                    ui.add_space(8.0);
                    widgets::hint(ui, title);
                    ui.add_space(2.0);
                    for entry in entries {
                        let on = at == self.cursor;
                        let response = row(ui, entry, on);
                        if on && follow {
                            response.scroll_to_me(None);
                        }
                        if response.clicked() || (on && enter) {
                            chosen = Some(entry.choice.clone());
                        }
                        at += 1;
                    }
                }
            });
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_a_word_beat_scattered_letters() {
        let command = |name: &str| Command::new((), "All", Icon::Play, name);
        let all = [
            command("Start all pages"),
            command("Go to Settings"),
            command("Setup"),
        ];
        let found = results(&all, "set");
        let names: Vec<_> = found[0].1.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Setup", "Go to Settings"]);
        assert_eq!(results(&all, "")[0].1.len(), 3);
        assert!(results(&all, "zzz").is_empty());
    }
}
