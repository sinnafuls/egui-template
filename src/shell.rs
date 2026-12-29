//! What surrounds every page: sidebar, title bar, window buttons, and the
//! window itself. Windows draws none of it.

use eframe::egui::{
    self, Align2, Color32, Pos2, Rect, Sense, Ui, ViewportCommand, WidgetInfo, accesskit::Role,
    vec2,
};

use crate::icons::{self, Icon};
use crate::theme::{self, Theme, Type};
use crate::{widgets, win};

const WINDOW_BUTTON: egui::Vec2 = vec2(40.0, theme::TITLE_BAR);

/// Options for a window without the Windows title bar.
pub fn native_options(title: &str, icon_svg: &str) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_inner_size([1180.0, 720.0])
        .with_min_inner_size([820.0, 480.0]);
    if let Some(icon) = icons::app_icon(icon_svg) {
        viewport = viewport.with_icon(icon);
    }
    eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    }
}

/// An entry of the sidebar.
#[derive(Clone, Copy, Debug)]
pub struct Nav<'a, P> {
    pub page: P,
    pub title: &'a str,
    pub icon: Icon,
    /// A number beside the name.
    pub count: Option<usize>,
    /// At the foot of the sidebar.
    pub foot: bool,
}

/// In each frame: [`Shell::begin`], [`Shell::sidebar`], [`Shell::title_bar`],
/// the page, then [`Shell::end`].
#[derive(Default)]
pub struct Shell {
    frame: Option<win::Frame>,
    controls: Vec<Rect>,
    applied: Option<Theme>,
    animate: bool,
    /// The window is narrow: the sidebar shows icons only, and a page should
    /// hide its side panel.
    pub narrow: bool,
}

impl Shell {
    /// Installs the fonts and takes over the window frame.
    pub fn new(creation: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&creation.egui_ctx);
        Self {
            frame: win::Frame::install(creation, &creation.egui_ctx),
            animate: win::animations_enabled(),
            ..Self::default()
        }
    }

    pub fn begin(&mut self, ctx: &egui::Context, theme: &Theme) {
        if self.applied.as_ref() != Some(theme) {
            theme::apply(ctx, theme, self.animate);
            self.applied = Some(theme.clone());
            ctx.request_repaint();
        }
        self.controls.clear();
        self.narrow = ctx.content_rect().width() < theme::NARROW;
    }

    /// Returns true when the search box was pressed.
    pub fn sidebar<P: Copy + PartialEq>(
        &self,
        ui: &mut Ui,
        app: &str,
        current: &mut P,
        entries: &[Nav<'_, P>],
    ) -> bool {
        let p = widgets::palette(ui);
        let small = self.narrow;
        let width = if small {
            theme::SIDEBAR_COLLAPSED
        } else {
            theme::SIDEBAR
        };
        let margin = egui::Margin {
            left: 8,
            right: 8,
            top: 0,
            bottom: 8,
        };
        let mut search = false;
        egui::Panel::left("sidebar")
            .exact_size(width)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.surface).inner_margin(margin))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let size = vec2(ui.available_width(), theme::TITLE_BAR);
                let (top, _) = ui.allocate_exact_size(size, Sense::hover());
                let x = if small {
                    top.center().x
                } else {
                    top.left() + 18.0
                };
                let at = Pos2::new(x, top.center().y);
                icons::paint(ui.painter(), Icon::Mark, at, 18.0, p.text);
                if !small {
                    let at = Pos2::new(top.left() + 34.0, top.center().y);
                    ui.painter()
                        .text(at, Align2::LEFT_CENTER, app, Type::Page.font(), p.text);
                }
                search = search_box(ui, small);
                ui.add_space(6.0);
                for nav in entries.iter().filter(|nav| !nav.foot) {
                    entry(ui, nav, current, small);
                }
                let feet = entries.iter().filter(|nav| nav.foot);
                let height = feet.clone().count() as f32 * (theme::CONTROL + 2.0);
                ui.add_space((ui.available_height() - height).max(0.0));
                for nav in feet {
                    entry(ui, nav, current, small);
                }
                let edge = ui.clip_rect();
                ui.painter()
                    .vline(edge.right() - 0.5, edge.y_range(), (1.0, p.border));
            });
        search
    }

    /// The bar that moves the window. `actions` are right-aligned in it.
    pub fn title_bar(&mut self, ui: &mut Ui, title: &str, actions: impl FnOnce(&mut Ui)) {
        let p = widgets::palette(ui);
        egui::Panel::top("title bar")
            .exact_size(theme::TITLE_BAR)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.background))
            .show(ui, |ui| {
                let bar = ui.max_rect();
                ui.spacing_mut().item_spacing.x = 8.0;
                let font = Type::Page.font();
                let text = ui.painter().layout_no_wrap(title.to_owned(), font, p.text);
                let at = Pos2::new(bar.left() + 16.0, bar.center().y - text.size().y / 2.0);
                ui.painter().galley(at, text, p.text);

                // Right-aligned with last frame's width, so that Tab still
                // goes from left to right.
                let buttons = 3.0 * WINDOW_BUTTON.x;
                let id = egui::Id::unique(("title actions", title, self.narrow));
                let known: Option<f32> = ui.data(|d| d.get_temp(id));
                let left = bar.right() - buttons - 4.0 - known.unwrap_or(0.0);
                let area = Rect::from_min_max(
                    Pos2::new(left, bar.top()),
                    Pos2::new(left + 2000.0, bar.bottom()),
                );
                let builder = egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::left_to_right(egui::Align::Center));
                let used = ui.scope_builder(builder, actions).response.rect;
                let width = if used.width() > 1999.0 {
                    0.0
                } else {
                    used.width()
                };
                if known != Some(width) {
                    ui.data_mut(|d| d.insert_temp(id, width));
                    ui.ctx().request_discard("title bar width");
                }
                self.controls.push(used.with_max_x(used.left() + width));

                let area = Rect::from_min_max(
                    Pos2::new(bar.right() - buttons, bar.top()),
                    bar.right_bottom(),
                );
                let frame = self.frame.as_ref();
                // Above a dialog's backdrop: a window can always be closed.
                egui::Area::new(egui::Id::unique("window buttons"))
                    .order(egui::Order::Tooltip)
                    .fixed_pos(area.min)
                    // Moved on screen by egui, its layer would cover the bar.
                    .constrain(false)
                    .show(ui.ctx(), |ui| window_buttons(frame, ui, area));
                self.controls.push(area);
                ui.painter()
                    .hline(bar.x_range(), bar.bottom() - 0.5, (1.0, p.border));
            });
    }

    /// Tells Windows which part of the title bar moves the window. `dialog`
    /// is the area of an open dialog, which may reach into the bar.
    pub fn end(&mut self, ctx: &egui::Context, dialog: Option<Rect>) {
        let Some(frame) = &self.frame else {
            return;
        };
        let scale = ctx.pixels_per_point();
        let physical = |r: Rect| {
            Rect::from_min_max(
                (r.min.to_vec2() * scale).to_pos2(),
                (r.max.to_vec2() * scale).to_pos2(),
            )
        };
        let area = ctx.content_rect();
        let maximise = Rect::from_min_size(
            Pos2::new(area.right() - 2.0 * WINDOW_BUTTON.x, area.top()),
            WINDOW_BUTTON,
        );
        // A menu may reach into the bar and must not drag the window.
        let title = if egui::Popup::is_any_open(ctx) {
            0.0
        } else {
            theme::TITLE_BAR * scale
        };
        self.controls.extend(dialog);
        frame.set_regions(win::Regions {
            title,
            controls: self.controls.drain(..).map(physical).collect(),
            maximise: Some(physical(maximise)),
            border: 6.0 * scale,
        });
    }
}

/// Opens the command palette.
fn search_box(ui: &mut Ui, small: bool) -> bool {
    let p = widgets::palette(ui);
    let size = vec2(ui.available_width(), theme::CONTROL);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Search everything"));
    let fill = if response.hovered() {
        p.selected
    } else {
        p.background
    };
    ui.painter().rect(
        rect,
        theme::RADIUS_CONTROL,
        fill,
        egui::Stroke::new(1.0, p.border),
        egui::StrokeKind::Inside,
    );
    widgets::focus_ring(ui, &response, theme::RADIUS_CONTROL);
    let x = if small {
        rect.center().x
    } else {
        rect.left() + 16.0
    };
    let at = Pos2::new(x, rect.center().y);
    icons::paint(ui.painter(), Icon::Search, at, theme::ICON, p.text3);
    if !small {
        for (words, style, x, align) in [
            (
                "Search",
                Type::Body,
                rect.left() + 32.0,
                Align2::LEFT_CENTER,
            ),
            (
                "Ctrl K",
                Type::Secondary,
                rect.right() - 8.0,
                Align2::RIGHT_CENTER,
            ),
        ] {
            let at = Pos2::new(x, rect.center().y);
            ui.painter().text(at, align, words, style.font(), p.text3);
        }
    }
    response
        .on_hover_text("Search everything, Ctrl K")
        .clicked()
}

fn entry<P: Copy + PartialEq>(ui: &mut Ui, nav: &Nav<'_, P>, current: &mut P, small: bool) {
    let p = widgets::palette(ui);
    let on = *current == nav.page;
    let size = vec2(ui.available_width(), theme::CONTROL);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, nav.title));
    let fill = match (on, response.hovered()) {
        (true, _) => p.selected,
        (false, true) => p.hover,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, theme::RADIUS_CONTROL, fill);
    widgets::focus_ring(ui, &response, theme::RADIUS_CONTROL);
    let colour = if on { p.text } else { p.text2 };
    let y = rect.center().y;
    let x = if small {
        rect.center().x
    } else {
        rect.left() + 16.0
    };
    icons::paint(ui.painter(), nav.icon, Pos2::new(x, y), theme::ICON, colour);
    if !small {
        let style = if on { Type::Strong } else { Type::Body };
        let at = Pos2::new(rect.left() + 32.0, y);
        ui.painter()
            .text(at, Align2::LEFT_CENTER, nav.title, style.font(), colour);
        if let Some(count) = nav.count {
            let at = Pos2::new(rect.right() - 8.0, y);
            let font = Type::Secondary.font();
            ui.painter()
                .text(at, Align2::RIGHT_CENTER, count.to_string(), font, p.text3);
        }
    }
    let response = if small {
        response.on_hover_text(nav.title)
    } else {
        response
    };
    if response.clicked() {
        *current = nav.page;
    }
}

fn window_buttons(frame: Option<&win::Frame>, ui: &mut Ui, area: Rect) {
    ui.allocate_rect(area, Sense::hover());
    let maximised = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    let p = widgets::palette(ui);
    let button = |ui: &mut Ui, at: usize, name: &str, forced: bool| {
        let min = area.min + vec2(at as f32 * WINDOW_BUTTON.x, 0.0);
        let rect = Rect::from_min_size(min, WINDOW_BUTTON);
        let response = ui.interact(rect, ui.scope_id().with(name), Sense::CLICK);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        let hot = response.hovered() || forced;
        let mut colour = p.text2;
        if hot {
            let close = at == 2;
            let fill = if close {
                Color32::from_rgb(0xc4, 0x2b, 0x1c)
            } else {
                p.selected
            };
            ui.painter().rect_filled(rect, 0, fill);
            colour = if close { Color32::WHITE } else { p.text };
        }
        (rect, colour, response.clicked())
    };

    let (rect, colour, clicked) = button(ui, 0, "Minimise", false);
    icons::paint(ui.painter(), Icon::Min, rect.center(), theme::ICON, colour);
    if clicked {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    let over = frame.is_some_and(win::Frame::over_maximise);
    let name = if maximised { "Restore" } else { "Maximise" };
    let (rect, colour, clicked) = button(ui, 1, name, over);
    let square = Rect::from_center_size(rect.center(), vec2(9.0, 9.0));
    let line = egui::Stroke::new(1.0, colour);
    if maximised {
        let back = square.shrink(1.0).translate(vec2(2.0, -2.0));
        ui.painter()
            .rect_stroke(back, 1, line, egui::StrokeKind::Inside);
        let front = square.shrink(1.0).translate(vec2(-1.0, 1.0));
        ui.painter().rect_filled(front, 1, p.background);
        ui.painter()
            .rect_stroke(front, 1, line, egui::StrokeKind::Inside);
    } else {
        ui.painter()
            .rect_stroke(square, 1, line, egui::StrokeKind::Inside);
    }
    if clicked {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!maximised));
    }

    let (rect, colour, clicked) = button(ui, 2, "Close window", false);
    icons::paint(
        ui.painter(),
        Icon::Close,
        rect.center(),
        theme::ICON,
        colour,
    );
    if clicked {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}
