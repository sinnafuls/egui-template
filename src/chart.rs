//! Graphs: lines over a grid, a curve shaped by dragging points, a sparkline.
//!
//! The curve comes from the equaliser of Suzu.

use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align2, Color32, CursorIcon, EventFilter, Key, Mesh, Modifiers, Painter, Pos2, Rect,
    Response, Sense, Shape, Stroke, Ui, WidgetInfo, accesskit::Role, pos2, remap, vec2,
};

use crate::theme::Type;
use crate::widgets;

const HANDLE: f32 = 5.0;
const GRAB: f32 = 24.0;

/// What an axis covers and where its lines and labels are.
#[derive(Clone, Debug)]
pub struct Axis<'a> {
    pub range: RangeInclusive<f32>,
    /// Each step multiplies, as for frequencies. The range must be above 0.
    pub log: bool,
    pub ticks: &'a [(f32, &'a str)],
}

impl<'a> Axis<'a> {
    pub fn new(range: RangeInclusive<f32>, ticks: &'a [(f32, &'a str)]) -> Self {
        Self {
            range,
            log: false,
            ticks,
        }
    }

    pub fn log(mut self) -> Self {
        self.log = true;
        self
    }

    /// From 0 at the start of the axis to 1 at its end.
    fn part(&self, value: f32) -> f32 {
        let (from, to) = (*self.range.start(), *self.range.end());
        if self.log {
            (value / from).ln() / (to / from).ln()
        } else {
            (value - from) / (to - from)
        }
    }

    fn value(&self, part: f32) -> f32 {
        let (from, to) = (*self.range.start(), *self.range.end());
        let part = part.clamp(0.0, 1.0);
        if self.log {
            from * (to / from).powf(part)
        } else {
            from + (to - from) * part
        }
    }
}

struct Plot<'a> {
    rect: Rect,
    x: &'a Axis<'a>,
    y: &'a Axis<'a>,
}

impl Plot<'_> {
    fn at(&self, [x, y]: [f32; 2]) -> Pos2 {
        pos2(
            self.rect.left() + self.rect.width() * self.x.part(x),
            self.rect.bottom() - self.rect.height() * self.y.part(y),
        )
    }

    fn value(&self, at: Pos2) -> [f32; 2] {
        [
            self.x.value((at.x - self.rect.left()) / self.rect.width()),
            self.y
                .value((self.rect.bottom() - at.y) / self.rect.height()),
        ]
    }

    /// The line the fill hangs from: 0, or the edge nearest to it.
    fn base(&self) -> f32 {
        let zero = if self.y.log {
            *self.y.range.start()
        } else {
            0.0
        };
        let zero = zero.clamp(*self.y.range.start(), *self.y.range.end());
        self.at([*self.x.range.start(), zero]).y
    }

    fn grid(&self, ui: &Ui) {
        let p = widgets::palette(ui);
        let font = Type::Secondary.font();
        for (value, label) in self.y.ticks {
            let y = self.at([*self.x.range.start(), *value]).y;
            let colour = if *value == 0.0 { p.border } else { p.row_line };
            ui.painter().hline(self.rect.x_range(), y, (1.0, colour));
            let at = pos2(self.rect.left() - 8.0, y);
            let anchor = Align2::RIGHT_CENTER;
            ui.painter().text(at, anchor, label, font.clone(), p.text3);
        }
        for (value, label) in self.x.ticks {
            let x = self.at([*value, *self.y.range.start()]).x;
            ui.painter()
                .vline(x, self.rect.y_range(), (1.0, p.row_line));
            let at = pos2(x, self.rect.bottom() + 14.0);
            let anchor = Align2::CENTER_CENTER;
            ui.painter().text(at, anchor, label, font.clone(), p.text3);
        }
    }

    fn line(&self, painter: &Painter, values: &[[f32; 2]], colour: Color32, filled: bool) {
        let points: Vec<Pos2> = values.iter().map(|v| self.at(*v)).collect();
        if filled {
            painter.add(fill(&points, self.base(), colour.gamma_multiply(0.08)));
        }
        painter.add(Shape::line(points, Stroke::new(1.5, colour)));
    }
}

fn frame<'a>(
    ui: &mut Ui,
    height: f32,
    x: &'a Axis<'a>,
    y: &'a Axis<'a>,
    sense: Sense,
) -> (Plot<'a>, Response) {
    let size = vec2(ui.available_width(), height);
    let (area, response) = ui.allocate_exact_size(size, sense);
    let rect = Rect::from_min_max(area.min + vec2(44.0, 10.0), area.max - vec2(16.0, 26.0));
    let plot = Plot { rect, x, y };
    plot.grid(ui);
    (plot, response)
}

/// A line of a [`chart`], its points from left to right.
#[derive(Clone, Debug)]
pub struct Series {
    pub name: String,
    pub points: Vec<[f32; 2]>,
    pub colour: Color32,
    /// Shades what lies between the line and 0.
    pub filled: bool,
}

/// Lines over a grid. Under the pointer it tells the values.
pub fn chart(
    ui: &mut Ui,
    name: &str,
    height: f32,
    x: &Axis<'_>,
    y: &Axis<'_>,
    series: &[Series],
) -> Response {
    let p = widgets::palette(ui);
    let (plot, response) = frame(ui, height, x, y, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    let painter = ui.painter().with_clip_rect(plot.rect.expand(2.0));
    for each in series {
        plot.line(&painter, &each.points, each.colour, each.filled);
    }
    let hover = response.hover_pos().filter(|at| plot.rect.contains(*at));
    let Some(at) = hover else {
        return response;
    };
    painter.vline(at.x, plot.rect.y_range(), (1.0, p.border));
    let mut words = Vec::new();
    for each in series {
        let near = |v: &&[f32; 2]| (plot.at(**v).x - at.x).abs();
        let nearest = each
            .points
            .iter()
            .min_by(|a, b| near(a).total_cmp(&near(b)));
        if let Some(value) = nearest {
            painter.circle_filled(plot.at(*value), 3.0, each.colour);
            words.push(format!("{}: {:.1}", each.name, value[1]));
        }
    }
    response.on_hover_text_at_pointer(words.join("\n"))
}

/// A curve the user shapes by dragging `handles`. `line` tells its height at
/// some x. Arrow keys move the handle that has the keyboard, with Shift finely,
/// and a double click calls `reset`. The response is marked changed.
#[expect(clippy::too_many_arguments, reason = "each is one plain thing")]
pub fn curve(
    ui: &mut Ui,
    name: &str,
    height: f32,
    x: &Axis<'_>,
    y: &Axis<'_>,
    handles: &mut [[f32; 2]],
    selected: &mut Option<usize>,
    line: impl Fn(&[[f32; 2]], f32) -> f32,
    reset: impl Fn(&mut [f32; 2]),
) -> Response {
    let p = widgets::palette(ui);
    let (plot, mut response) = frame(ui, height, x, y, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    if response.clicked() {
        *selected = None;
    }
    let mut grabbed = Vec::with_capacity(handles.len());
    for (at, handle) in handles.iter_mut().enumerate() {
        let before = *handle;
        let area = Rect::from_center_size(plot.at(*handle), egui::Vec2::splat(GRAB));
        let id = response.id.with(at);
        let one = ui.interact(area, id, Sense::click_and_drag());
        one.widget_info(|| {
            WidgetInfo::slider(true, before[1].into(), format!("{name} {}", at + 1))
        });
        if one.clicked() || one.drag_started() || one.gained_focus() {
            *selected = Some(at);
        }
        if one.clicked() {
            one.request_focus();
        }
        let fine = if ui.input(|i| i.modifiers.shift) {
            0.1
        } else {
            1.0
        };
        let mut by = one.drag_delta() * fine;
        if one.has_focus() {
            by += arrows(ui, id) * fine * 4.0;
        }
        if by != egui::Vec2::ZERO {
            let moved = plot.value(plot.at(*handle) + by);
            // A straight drag leaves the other value exactly as it was.
            if by.x != 0.0 {
                handle[0] = moved[0];
            }
            if by.y != 0.0 {
                handle[1] = moved[1];
            }
        }
        if one.double_clicked() {
            reset(handle);
        }
        if *handle != before {
            response.mark_changed();
        }
        grabbed.push(one.on_hover_and_drag_cursor(CursorIcon::Grab));
    }

    let painter = ui
        .painter()
        .with_clip_rect(plot.rect.expand2(vec2(1.0, 6.0)));
    let steps = (plot.rect.width() / 2.0).ceil().max(2.0);
    let point = |step: u32| {
        let at = x.value(step as f32 / steps);
        [at, line(handles, at)]
    };
    let points: Vec<[f32; 2]> = (0..=steps as u32).map(point).collect();
    plot.line(&painter, &points, p.accent, true);
    for (at, (handle, one)) in handles.iter().zip(&grabbed).enumerate() {
        let radius = if one.hovered() || one.dragged() {
            HANDLE + 1.0
        } else {
            HANDLE
        };
        let on = *selected == Some(at);
        let fill = if on { p.accent } else { p.background };
        let centre = plot.at(*handle);
        ui.painter()
            .circle(centre, radius, fill, Stroke::new(1.5, p.accent));
        if one.has_focus() {
            ui.painter()
                .circle_stroke(centre, radius + 3.0, Stroke::new(2.0, p.accent));
        }
    }
    response
}

fn arrows(ui: &Ui, id: egui::Id) -> egui::Vec2 {
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        ..EventFilter::default()
    };
    ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
    ui.input_mut(|i| {
        let mut count = |key| {
            let plain = i.count_and_consume_key(Modifiers::NONE, key);
            (plain + i.count_and_consume_key(Modifiers::SHIFT, key)) as f32
        };
        vec2(
            count(Key::ArrowRight) - count(Key::ArrowLeft),
            count(Key::ArrowDown) - count(Key::ArrowUp),
        )
    })
}

/// A tiny line without axes, for a table or a card.
pub fn sparkline(ui: &mut Ui, name: &str, size: egui::Vec2, values: &[f32]) -> Response {
    let p = widgets::palette(ui);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    let low = values.iter().copied().fold(f32::INFINITY, f32::min);
    let high = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if values.len() < 2 || high <= low {
        ui.painter()
            .hline(rect.x_range(), rect.center().y, (1.5, p.text3));
        return response;
    }
    let inside = rect.shrink(1.5);
    let last = (values.len() - 1) as f32;
    let point = |(n, value): (usize, &f32)| {
        pos2(
            inside.left() + inside.width() * n as f32 / last,
            remap(*value, low..=high, inside.bottom()..=inside.top()),
        )
    };
    let points: Vec<Pos2> = values.iter().enumerate().map(point).collect();
    ui.painter()
        .add(fill(&points, rect.bottom(), p.accent.gamma_multiply(0.08)));
    ui.painter()
        .add(Shape::line(points, Stroke::new(1.5, p.accent)));
    response
}

/// The area between a line and `base`.
fn fill(points: &[Pos2], base: f32, colour: Color32) -> Shape {
    let mut mesh = Mesh::default();
    let mut quad = |a: Pos2, b: Pos2| {
        let first = mesh.vertices.len() as u32;
        for at in [a, b, pos2(b.x, base), pos2(a.x, base)] {
            mesh.colored_vertex(at, colour);
        }
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first, first + 2, first + 3);
    };
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.y - base) * (b.y - base) < 0.0 {
            let cross = pos2(remap(base, a.y..=b.y, a.x..=b.x), base);
            quad(a, cross);
            quad(cross, b);
        } else {
            quad(a, b);
        }
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_and_its_value_belong_together() {
        let x = Axis::new(20.0..=20_000.0, &[]).log();
        let y = Axis::new(-12.0..=12.0, &[]);
        let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(300.0, 100.0));
        let plot = Plot { rect, x: &x, y: &y };
        assert_eq!(plot.at([20.0, 12.0]), rect.left_top());
        assert!((plot.at([632.45, 0.0]) - rect.center()).length() < 0.1);
        let [fx, fy] = plot.value(plot.at([1000.0, -3.0]));
        assert!((fx - 1000.0).abs() < 0.5 && (fy + 3.0).abs() < 0.01);
        // Dragged outside, it stays on the axis.
        assert_eq!(plot.value(pos2(-500.0, 900.0)), [20.0, -12.0]);
    }
}
