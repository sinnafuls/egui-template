//! Design tokens and components for desktop apps with egui on Windows.
//!
//! `theme` holds the tokens, `widgets` the controls, `shell` the window around
//! a page. See `DESIGN.md` for the rules and `template/` for a whole app.

#[cfg(not(windows))]
compile_error!("the window frame in `win.rs` is written for Windows only");

pub mod chart;
pub mod command;
pub mod editor;
pub mod extra;
pub mod icons;
pub mod shell;
pub mod theme;
pub mod toasts;
pub mod widgets;
pub mod win;

pub use eframe;
pub use eframe::egui;
