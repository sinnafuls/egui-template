//! Notices in the bottom right corner. The newest lies on top of the others,
//! and all are shown while the pointer or the keyboard is on them.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit::Role, vec2,
};

use crate::icons::{self, Icon};
use crate::theme::{self, Type};
use crate::widgets::{self, Button, Tone};

const WIDTH: f32 = 356.0;
const EDGE: f32 = 16.0;
/// Room for the round button on the corner of a card.
const CORNER: f32 = 8.0;
/// What shows of each card behind the newest.
const PEEK: f32 = 9.0;
const MAX_PEEKS: usize = 2;
const MAX_LINES: usize = 5;
/// The oldest goes when there are more.
const MOST: usize = 20;
const SHOWN_FOR: Duration = Duration::from_secs(5);
const FADE: Duration = Duration::from_millis(150);
/// Longer gaps between frames mean that nobody saw them.
const LONGEST_STEP: Duration = Duration::from_millis(250);

/// `A` is what the app does when the button of a toast is pressed.
#[derive(Clone, Debug)]
pub struct Toast<A> {
    pub tone: Tone,
    pub title: String,
    pub body: String,
    pub action: Option<(String, A)>,
    /// Time on screen, not counting while it is being read.
    age: Duration,
}

impl<A> Toast<A> {
    pub fn new(tone: Tone, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            tone,
            title: title.into(),
            body: body.into(),
            action: None,
            age: Duration::ZERO,
        }
    }

    pub fn action(mut self, words: impl Into<String>, action: A) -> Self {
        self.action = Some((words.into(), action));
        self
    }

    /// Only news that asks for nothing goes away by itself.
    fn passes(&self) -> bool {
        !matches!(self.tone, Tone::Warning | Tone::Error) && self.action.is_none()
    }
}

/// Keep one in the app and call [`Toasts::show`] after the page is drawn.
pub struct Toasts<A> {
    all: Vec<Toast<A>>,
    /// Height of a bar at the foot of the page whose buttons stay reachable.
    /// The page sets it in each frame.
    pub foot: f32,
    /// Where they were in the last frame.
    area: Option<Rect>,
    focused: bool,
    last_frame: Option<Instant>,
}

impl<A> Default for Toasts<A> {
    fn default() -> Self {
        Self {
            all: Vec::new(),
            foot: 0.0,
            area: None,
            focused: false,
            last_frame: None,
        }
    }
}

#[derive(Default)]
struct Pressed {
    dismiss: bool,
    act: bool,
    focused: bool,
}

impl<A> Toasts<A> {
    pub fn push(&mut self, toast: Toast<A>) {
        self.all.push(toast);
        if self.all.len() > MOST {
            self.all.remove(0);
        }
    }

    pub fn success(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.push(Toast::new(Tone::Success, title, body));
    }

    pub fn warn(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.push(Toast::new(Tone::Warning, title, body));
    }

    pub fn error(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.push(Toast::new(Tone::Error, title, body));
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// Lets time pass. `held` while they are being read.
    fn age(&mut self, step: Duration, held: bool) {
        for toast in &mut self.all {
            let aged = toast.age + step;
            toast.age = if held {
                aged.min(FADE).max(toast.age)
            } else {
                aged
            };
        }
        self.all.retain(|t| !t.passes() || t.age < SHOWN_FOR);
    }

    /// Draws them and returns the action of a pressed button. `covered` while
    /// a dialog is open, which the pointer cannot reach through.
    pub fn show(&mut self, ctx: &egui::Context, covered: bool) -> Option<A> {
        let now = Instant::now();
        let last = self.last_frame.replace(now).unwrap_or(now);
        let step = now.saturating_duration_since(last).min(LONGEST_STEP);
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let hit = self.area.zip(pointer).is_some_and(|(a, at)| a.contains(at));
        let open = (hit && !covered) || self.focused;
        // Left alone while another window is in use, so that nothing is missed.
        let away = !ctx.input(|i| i.raw.focused);
        self.age(step, open || away);
        let below = std::mem::take(&mut self.foot) + EDGE;
        let Some(newest) = self.all.len().checked_sub(1) else {
            *self = Self::default();
            return None;
        };
        let animate = ctx.global_style().animation_time > 0.0;
        if animate && self.all.iter().any(|t| t.age < FADE) {
            ctx.request_repaint();
        } else if !open && !away && self.all.iter().any(Toast::passes) {
            ctx.request_repaint_after(LONGEST_STEP);
        }

        let screen = ctx.content_rect();
        let width = WIDTH.min(screen.width() - 2.0 * EDGE);
        let tallest = (screen.height() - theme::TITLE_BAR - below - EDGE).max(80.0);
        let (mut chosen, mut focused) = (None, false);
        let shown = egui::Area::new(egui::Id::unique("toasts"))
            // Above the page and below menus and dialogs.
            .order(egui::Order::Middle)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-EDGE, -below))
            .show(ctx, |ui| {
                ui.set_width(width + CORNER);
                let scroll = egui::ScrollArea::vertical()
                    .max_height(tallest)
                    .min_scrolled_height(tallest)
                    .stick_to_bottom(true);
                scroll.show(ui, |ui| {
                    ui.set_width(width + CORNER);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let first = if open { 0 } else { newest };
                    peeks(ui, first);
                    for (at, toast) in self.all.iter().enumerate().skip(first) {
                        let pressed = card(ui, toast, animate);
                        focused |= pressed.focused;
                        if pressed.dismiss || pressed.act {
                            chosen = Some((at, pressed.act));
                        }
                    }
                });
            });
        let area = shown.response.rect;
        if self.area.is_none_or(|old| old.size() != area.size()) {
            // Placed by its last size.
            ctx.request_discard("size of the toasts");
        }
        self.area = Some(area);
        self.focused = focused;
        let (at, act) = chosen?;
        self.focused = false;
        let gone = self.all.remove(at);
        gone.action.filter(|_| act).map(|(_, action)| action)
    }
}

/// The edges of the cards behind the newest one.
fn peeks(ui: &mut Ui, behind: usize) {
    let shown = behind.min(MAX_PEEKS);
    if shown == 0 {
        return;
    }
    let p = widgets::palette(ui);
    let size = vec2(ui.available_width(), shown as f32 * PEEK);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let words = format!("{behind} more");
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
    for depth in (1..=shown).rev() {
        let inset = depth as f32 * PEEK;
        // The card of the newest covers the lower part.
        let top = rect.bottom() + CORNER - inset;
        let card = Rect::from_min_max(
            Pos2::new(rect.left() + CORNER + inset, top),
            Pos2::new(rect.right() - inset, top + 2.0 * PEEK),
        );
        let line = Stroke::new(1.0, p.border);
        let radius = theme::RADIUS_CARD;
        ui.painter()
            .rect(card, radius, p.surface, line, StrokeKind::Inside);
    }
}

/// One card with an icon, its text and at most one button.
fn card<A>(ui: &mut Ui, toast: &Toast<A>, animate: bool) -> Pressed {
    ui.scope(|ui| {
        if animate && toast.age < FADE {
            let shown = toast.age.as_secs_f32() / FADE.as_secs_f32();
            ui.multiply_opacity(shown.max(0.2));
        }
        draw(ui, toast)
    })
    .inner
}

fn draw<A>(ui: &mut Ui, toast: &Toast<A>) -> Pressed {
    let p = widgets::palette(ui);
    let mut pressed = Pressed::default();
    let outside = egui::Margin {
        left: CORNER as i8,
        right: 0,
        top: CORNER as i8,
        bottom: 0,
    };
    let frame = egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(theme::RADIUS_CARD)
        .inner_margin(egui::Margin::symmetric(14, 12))
        .outer_margin(outside);
    let card = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let mark = match toast.tone {
                Tone::Error => Icon::Error,
                Tone::Warning => Icon::Warn,
                Tone::Success => Icon::OkCircle,
                Tone::Plain | Tone::Muted => Icon::Info,
            };
            widgets::icon(ui, mark, toast.tone.colour(p));
            ui.vertical(|ui| {
                line(ui, &toast.title, Type::Strong, p.text);
                line(ui, &toast.body, Type::Body, p.text3);
                if let Some((words, _)) = &toast.action {
                    ui.add_space(8.0);
                    let response = ui.add(Button::new(words));
                    pressed.act = response.clicked();
                    pressed.focused = response.has_focus();
                }
            });
        });
    });
    {
        let at = card.response.rect.min + vec2(CORNER + 4.0, CORNER + 4.0);
        let area = Rect::from_center_size(at, vec2(20.0, 20.0));
        let response = ui.interact(area, ui.next_auto_id(), Sense::click());
        ui.skip_ahead_auto_ids(1);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Dismiss"));
        let fill = if response.hovered() {
            p.selected
        } else {
            p.surface
        };
        let edge = if response.has_focus() {
            p.accent
        } else {
            p.border
        };
        ui.painter().circle(at, 10.0, fill, Stroke::new(1.0, edge));
        icons::paint(ui.painter(), Icon::Close, at, 11.0, p.text2);
        pressed.dismiss = response.clicked();
        pressed.focused |= response.has_focus();
    }
    pressed
}

/// Wrapped text. What does not fit is cut off and shown on hover.
fn line(ui: &mut Ui, words: &str, style: Type, colour: egui::Color32) {
    if words.trim().is_empty() {
        return;
    }
    let format = egui::TextFormat {
        line_height: Some(style.line_height()),
        ..egui::TextFormat::simple(style.font(), colour)
    };
    let mut job = egui::text::LayoutJob::single_section(words.to_owned(), format);
    job.wrap.max_rows = MAX_LINES;
    ui.add(egui::Label::new(job).wrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_news_goes_away_and_not_while_it_is_read() {
        let mut toasts = Toasts::default();
        toasts.success("Saved", "");
        toasts.push(Toast::new(Tone::Success, "Update", "").action("See it", ()));
        toasts.warn("Careful", "");
        toasts.error("Failed", "");
        toasts.age(SHOWN_FOR * 2, true);
        assert_eq!(toasts.len(), 4);
        toasts.age(SHOWN_FOR, false);
        toasts.age(SHOWN_FOR * 100, false);
        assert_eq!(toasts.len(), 3);
    }
}
