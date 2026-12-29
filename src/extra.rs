//! Smaller parts that a page needs now and then.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, accesskit::Role, vec2,
};

use crate::icons::{self, Icon};
use crate::theme::{self, Type};
use crate::widgets::{self, Tone, palette};

/// One of a few choices, side by side.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: &mut T, all: &[(T, &str)]) -> Response {
    let p = palette(ui);
    let font = Type::Strong.font();
    let galleys: Vec<_> = all
        .iter()
        .map(|(_, name)| {
            let text = (*name).to_owned();
            ui.painter().layout_no_wrap(text, font.clone(), p.text)
        })
        .collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x.ceil() + 24.0).collect();
    let size = vec2(widths.iter().sum(), theme::CONTROL);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::hover());
    let line = Stroke::new(1.0, p.border);
    let radius = theme::RADIUS_CONTROL;
    ui.painter()
        .rect(rect, radius, p.surface, line, StrokeKind::Inside);
    let mut x = rect.left();
    for ((value, name), (galley, width)) in all.iter().zip(galleys.into_iter().zip(widths)) {
        let part = Rect::from_min_size(Pos2::new(x, rect.top()), vec2(width, rect.height()));
        x += width;
        let one = ui.interact(part, response.id.with(name), Sense::click());
        let on = *current == *value;
        let enabled = ui.is_enabled();
        one.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, on, *name));
        let inside = part.shrink(3.0);
        if on {
            ui.painter().rect_filled(inside, 4, p.selected);
        } else if one.hovered() {
            ui.painter().rect_filled(inside, 4, p.hover);
        }
        let at = part.center() - galley.size() / 2.0;
        let colour = if on { p.text } else { p.text3 };
        ui.painter()
            .galley_with_override_text_color(at, galley, colour);
        widgets::focus_ring(ui, &one, radius);
        if one.clicked() && !on {
            *current = *value;
            response.mark_changed();
        }
    }
    response
}

/// A number to drag, or to click and type. `3k` is 3000.
pub fn number(
    ui: &mut Ui,
    name: &str,
    value: &mut f64,
    range: RangeInclusive<f64>,
    decimals: usize,
    unit: &str,
) -> Response {
    let speed = 0.5 / 10_f64.powi(decimals as i32);
    let field = egui::DragValue::new(value)
        .range(range)
        .max_decimals(decimals)
        .speed(speed)
        .suffix(unit)
        .custom_parser(parse);
    let response = ui.add(field);
    response.widget_info(|| WidgetInfo::labeled(Role::SpinButton, true, name));
    response
}

fn parse(text: &str) -> Option<f64> {
    let text = text.trim().to_lowercase();
    let text = text.replace('\u{2212}', "-").replace(',', ".");
    let end = text.rfind(|c: char| c.is_ascii_digit() || c == '.')? + 1;
    let scale = if text[end..].trim_start().starts_with('k') {
        1000.0
    } else {
        1.0
    };
    let number: f64 = text[..end].parse().ok()?;
    Some(number * scale)
}

pub fn slider(
    ui: &mut Ui,
    name: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    width: f32,
) -> Response {
    let p = palette(ui);
    let size = vec2(width, theme::CONTROL);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let track = rect.shrink2(vec2(8.0, 0.0));
    let (from, to) = (*range.start(), *range.end());
    let before = *value;
    if let Some(at) = response.interact_pointer_pos() {
        *value = egui::remap_clamp(at.x, track.x_range(), from..=to);
    }
    if response.has_focus() {
        let step = (to - from) / 20.0;
        let filter = egui::EventFilter {
            horizontal_arrows: true,
            ..egui::EventFilter::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        if ui.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            *value = (*value + step).min(to);
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            *value = (*value - step).max(from);
        }
    }
    if *value != before {
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::slider(enabled, f64::from(*value), name));
    let y = rect.center().y;
    let x = egui::remap_clamp(*value, from..=to, track.x_range());
    let bar = Stroke::new(3.0, p.border);
    ui.painter().hline(track.x_range(), y, bar);
    ui.painter()
        .hline(track.left()..=x, y, Stroke::new(3.0, p.accent));
    let radius = if response.hovered() || response.dragged() {
        7.0
    } else {
        6.0
    };
    ui.painter()
        .circle_filled(Pos2::new(x, y), radius, p.accent);
    widgets::focus_ring(ui, &response, theme::RADIUS_CONTROL);
    response
}

/// How far something is, from 0 to 1. `None` while nobody knows.
pub fn progress(ui: &mut Ui, name: &str, part: Option<f32>, width: f32) -> Response {
    let p = palette(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, name));
    let radius = CornerRadius::same(3);
    ui.painter().rect_filled(rect, radius, p.selected);
    let (left, right) = match part {
        Some(part) => (0.0, part.clamp(0.0, 1.0)),
        None => {
            let at = widgets::spin(ui) / std::f32::consts::TAU * 1.3;
            ((at - 0.3).max(0.0), at.min(1.0))
        }
    };
    let x = |part: f32| rect.left() + rect.width() * part;
    let done = Rect::from_x_y_ranges(x(left)..=x(right), rect.y_range());
    ui.painter().rect_filled(done, radius, p.accent);
    response
}

/// A short word in a rounded box, such as "Beta" or a count.
pub fn badge(ui: &mut Ui, words: &str, tone: Tone) -> Response {
    let p = palette(ui);
    let colour = tone.colour(p);
    let font = Type::Secondary.font();
    let text = ui.painter().layout_no_wrap(words.to_owned(), font, colour);
    let size = vec2(text.size().x + 14.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
    ui.painter()
        .rect_filled(rect, 10, colour.gamma_multiply(0.14));
    ui.painter()
        .galley(rect.center() - text.size() / 2.0, text, colour);
    response
}

/// Keys as they look on the keyboard: `keys(ui, &["Ctrl", "K"])`.
pub fn keys(ui: &mut Ui, all: &[&str]) {
    let p = palette(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for key in all {
            let font = Type::Secondary.font();
            let text = ui
                .painter()
                .layout_no_wrap((*key).to_owned(), font, p.text2);
            let size = vec2((text.size().x + 10.0).max(20.0), 20.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, *key));
            let line = Stroke::new(1.0, p.border);
            ui.painter()
                .rect(rect, 4, p.surface, line, StrokeKind::Inside);
            ui.painter()
                .galley(rect.center() - text.size() / 2.0, text, p.text2);
        }
    });
}

/// What a page shows while it has nothing. `actions` holds its buttons.
pub fn empty(ui: &mut Ui, icon: Icon, title: &str, about: &str, actions: impl FnOnce(&mut Ui)) {
    let p = palette(ui);
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() / 2.0 - 90.0).max(16.0));
        let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
        icons::paint(ui.painter(), icon, rect.center(), 28.0, p.text3);
        ui.label(Type::Dialog.text(title));
        ui.label(Type::Body.text(about).color(p.text3));
        ui.add_space(6.0);
        // As wide as it was in the last frame, to be centred.
        let id = ui.make_persistent_id(("empty", title));
        let known: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - known) / 2.0).max(0.0));
            let used = ui.horizontal(actions).response.rect.width();
            if (used - known).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(id, used));
                ui.ctx().request_discard("width of the empty page");
            }
        });
    });
}

/// A line of a tree. `open` is `None` for what cannot be opened.
pub fn tree_row(
    ui: &mut Ui,
    name: &str,
    icon: Icon,
    depth: usize,
    open: Option<bool>,
    selected: bool,
) -> Response {
    const HEIGHT: f32 = 24.0;
    let p = palette(ui);
    let size = vec2(ui.available_width(), HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::TreeItem, enabled, selected, name));
    let fill = match (selected, response.hovered()) {
        (true, _) => p.selected,
        (false, true) => p.hover,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 4, fill);
    let y = rect.center().y;
    let left = rect.left() + 4.0 + depth as f32 * 14.0;
    if let Some(open) = open {
        let mark = if open { Icon::Down } else { Icon::Right };
        icons::paint(ui.painter(), mark, Pos2::new(left + 6.0, y), 12.0, p.text3);
    }
    icons::paint(ui.painter(), icon, Pos2::new(left + 22.0, y), 14.0, p.text2);
    let at = Pos2::new(left + 34.0, y);
    let room = rect.right() - at.x - 4.0;
    let colour = if selected { p.text } else { p.text2 };
    let left = Align2::LEFT_CENTER;
    let (cut, _) = widgets::line(ui.painter(), at, left, room, name, Type::Body, colour);
    widgets::focus_ring(ui, &response, theme::RADIUS_CHECKBOX);
    if cut {
        response.on_hover_text(name)
    } else {
        response
    }
}

/// A tab of an open document.
#[derive(Clone, Copy, Debug)]
pub struct DocTab<'a> {
    pub name: &'a str,
    /// Shows a dot until it is saved.
    pub unsaved: bool,
}

/// Tabs of open documents, each with a close button. Returns the one to close;
/// a middle click asks for it too.
pub fn doc_tabs(ui: &mut Ui, current: &mut usize, all: &[DocTab<'_>]) -> Option<usize> {
    const HEIGHT: f32 = 34.0;
    let p = palette(ui);
    let mut close = None;
    let size = vec2(ui.available_width(), HEIGHT);
    let (bar, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(bar, 0, p.surface);
    ui.painter()
        .hline(bar.x_range(), bar.bottom() - 0.5, (1.0, p.border));
    let builder = egui::UiBuilder::new().max_rect(bar).id_salt("doc tabs");
    ui.scope_builder(builder, |ui| {
        let scroll = egui::ScrollArea::horizontal()
            .auto_shrink(false)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        scroll.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (at, tab) in all.iter().enumerate() {
                    let on = *current == at;
                    let colour = if on { p.text } else { p.text3 };
                    let font = Type::Body.font();
                    let name = tab.name.to_owned();
                    let text = ui.painter().layout_no_wrap(name, font, colour);
                    let size = vec2(text.size().x.ceil() + 46.0, HEIGHT);
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, tab.name));
                    if on {
                        ui.painter().rect_filled(rect, 0, p.background);
                        ui.painter()
                            .hline(rect.x_range(), rect.top() + 1.0, (2.0, p.accent));
                    } else if response.hovered() {
                        ui.painter().rect_filled(rect, 0, p.hover);
                    }
                    ui.painter()
                        .vline(rect.right() - 0.5, rect.y_range(), (1.0, p.border));
                    let y = rect.center().y;
                    let place = Pos2::new(rect.left() + 12.0, y - text.size().y / 2.0);
                    ui.painter().galley(place, text, colour);
                    let centre = Pos2::new(rect.right() - 17.0, y);
                    let area = Rect::from_center_size(centre, vec2(20.0, 20.0));
                    let button = ui.interact(area, response.id.with("close"), Sense::click());
                    let label = format!("Close {}", tab.name);
                    button.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
                    if button.hovered() {
                        ui.painter().rect_filled(area, 4, p.selected);
                    }
                    if tab.unsaved && !button.hovered() {
                        ui.painter().circle_filled(centre, 4.0, p.text2);
                    } else if on || button.hovered() || response.hovered() {
                        icons::paint(ui.painter(), Icon::Close, centre, 12.0, p.text2);
                    }
                    let focus = response.has_focus();
                    if focus {
                        let line = Stroke::new(2.0, p.accent);
                        ui.painter().rect_stroke(rect, 0, line, StrokeKind::Inside);
                    }
                    widgets::focus_ring(ui, &button, theme::RADIUS_CHECKBOX);
                    if button.clicked() || response.middle_clicked() {
                        close = Some(at);
                    } else if response.clicked() {
                        *current = at;
                    }
                }
            });
        });
    });
    close
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn typed_numbers() {
        assert_eq!(parse("3k"), Some(3000.0));
        assert_eq!(parse(" 1.5 kHz "), Some(1500.0));
        assert_eq!(parse("\u{2212}2,5 dB"), Some(-2.5));
        assert_eq!(parse("dB"), None);
        assert_eq!(parse("--1"), None);
    }
}
