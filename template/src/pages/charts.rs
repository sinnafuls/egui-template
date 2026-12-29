//! Graphs. The curve is shaped with its points, like an equaliser.

use egui_kit::chart::{self, Axis, Series};
use egui_kit::egui::{self, Ui, vec2};
use egui_kit::extra::number;
use egui_kit::theme::Type;
use egui_kit::widgets::{self, Button};

use crate::app::App;

const START: [[f32; 2]; 4] = [[60.0, 5.0], [250.0, -3.0], [2_500.0, 4.0], [9_000.0, -4.5]];

const PITCH: [(f32, &str); 10] = [
    (20.0, "20"),
    (50.0, "50"),
    (100.0, "100"),
    (200.0, "200"),
    (500.0, "500"),
    (1_000.0, "1k"),
    (2_000.0, "2k"),
    (5_000.0, "5k"),
    (10_000.0, "10k"),
    (20_000.0, "20k"),
];
const LEVEL: [(f32, &str); 5] = [
    (-12.0, "\u{2212}12"),
    (-6.0, "\u{2212}6"),
    (0.0, "0"),
    (6.0, "+6"),
    (12.0, "+12"),
];

pub struct State {
    points: Vec<[f32; 2]>,
    selected: Option<usize>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            points: START.to_vec(),
            selected: Some(0),
        }
    }
}

/// A bump at each point, an octave or so wide. Only a picture of an
/// equaliser: a real one computes its filters.
fn bumps(points: &[[f32; 2]], x: f32) -> f32 {
    let bump = |[at, height]: &[f32; 2]| height * (-(x / at).log2().powi(2)).exp();
    points.iter().map(bump).sum()
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let state = &mut app.charts;
    let p = widgets::palette(ui);
    let content = |ui: &mut Ui| {
        ui.set_width(ui.available_width().min(900.0));
        ui.label(Type::Page.text("A curve to shape"));
        widgets::hint(
            ui,
            "Drag a point, or use the arrow keys. Shift moves it finely, a double click sets it to 0.",
        );
        let pitch = Axis::new(20.0..=20_000.0, &PITCH).log();
        let level = Axis::new(-12.0..=12.0, &LEVEL);
        let State { points, selected } = state;
        chart::curve(
            ui,
            "Point",
            300.0,
            &pitch,
            &level,
            points,
            selected,
            bumps,
            |point| point[1] = 0.0,
        );
        ui.horizontal(|ui| {
            if let Some(point) = selected.and_then(|at| points.get_mut(at)) {
                let [mut x, mut y] = point.map(f64::from);
                if number(ui, "Frequency", &mut x, 20.0..=20_000.0, 0, " Hz").changed() {
                    point[0] = x as f32;
                }
                if number(ui, "Level", &mut y, -12.0..=12.0, 1, " dB").changed() {
                    point[1] = y as f32;
                }
            }
            if ui.add(Button::new("Reset")).clicked() {
                *points = START.to_vec();
            }
        });

        ui.add_space(20.0);
        ui.label(Type::Page.text("Lines"));
        let wave = |step: u32, speed: f32, size: f32| {
            let x = step as f32 / 4.0;
            [x, 50.0 + size * (x * speed).sin() + x * 0.8]
        };
        let line = |name: &str, colour, filled, speed, size| Series {
            name: name.to_owned(),
            points: (0..=96).map(|step| wave(step, speed, size)).collect(),
            colour,
            filled,
        };
        let hours = [
            (0.0, "0"),
            (6.0, "6"),
            (12.0, "12"),
            (18.0, "18"),
            (24.0, "24"),
        ];
        let percent = [
            (0.0, "0"),
            (25.0, "25"),
            (50.0, "50"),
            (75.0, "75"),
            (100.0, "100"),
        ];
        chart::chart(
            ui,
            "Use over a day",
            220.0,
            &Axis::new(0.0..=24.0, &hours),
            &Axis::new(0.0..=100.0, &percent),
            &[
                line("Memory", p.accent, true, 0.5, 14.0),
                line("Processor", p.warning, false, 1.1, 20.0),
            ],
        );

        ui.add_space(20.0);
        ui.label(Type::Page.text("Sparklines"));
        ui.horizontal(|ui| {
            for speed in [0.4, 0.9, 1.7] {
                let values: Vec<f32> = (0..=60).map(|n| wave(n, speed, 14.0)[1]).collect();
                chart::sparkline(ui, "Sparkline", vec2(120.0, 32.0), &values);
                ui.add_space(12.0);
            }
        });
    };
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            egui::Frame::new().inner_margin(16).show(ui, content);
        });
}
