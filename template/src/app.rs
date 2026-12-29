//! The state of the app and what is drawn on every page.

use egui_kit::command::{Command, Finder};
use egui_kit::eframe;
use egui_kit::egui::{self, Key, Modifiers, Ui};
use egui_kit::icons::Icon;
use egui_kit::shell::{Nav, Shell};
use egui_kit::theme::{self, Theme};
use egui_kit::toasts::Toasts;
use egui_kit::widgets::{self, Button};

use crate::pages::{charts, components, files, items, settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Items,
    Files,
    Charts,
    Components,
    Settings,
}

impl Page {
    /// In sidebar order. Ctrl+1 and on open them.
    const ALL: [(Self, &str, Icon); 5] = [
        (Self::Items, "Items", Icon::List),
        (Self::Files, "Editor", Icon::Code),
        (Self::Charts, "Charts", Icon::Chart),
        (Self::Components, "Components", Icon::Grid),
        (Self::Settings, "Settings", Icon::Settings),
    ];

    fn title(self) -> &'static str {
        let found = Self::ALL.iter().find(|(page, ..)| *page == self);
        found.map_or("", |(_, title, _)| title)
    }
}

/// What a button in a toast or a line of the palette does. One place runs
/// them all: [`App::act`].
#[derive(Clone, Debug)]
pub enum Action {
    Open(Page),
    AddItem,
    AskRemove,
    NewFile,
    OpenFiles,
    OpenFolder,
    SaveFile,
}

/// One dialog at a time. Its fields live here, so that closing drops them.
pub enum Dialog {
    Palette(Finder),
    Add {
        name: String,
    },
    Remove(usize),
    /// It has changes that are not saved.
    CloseFile(u64),
    /// Another program changed the file.
    Overwrite(u64),
    /// The app is closing with unsaved files.
    Quit,
}

pub struct App {
    shell: Shell,
    ctx: egui::Context,
    may_close: bool,
    pub theme: Theme,
    pub page: Page,
    pub dialog: Option<Dialog>,
    pub toasts: Toasts<Action>,
    pub items: items::State,
    pub files: files::State,
    pub charts: charts::State,
    pub components: components::State,
    pub settings: settings::State,
}

impl App {
    pub fn new(creation: &eframe::CreationContext<'_>) -> Self {
        Self {
            shell: Shell::new(creation),
            ctx: creation.egui_ctx.clone(),
            may_close: false,
            theme: Theme::default(),
            page: Page::Items,
            dialog: None,
            toasts: Toasts::default(),
            items: items::State::default(),
            files: files::State::default(),
            charts: charts::State::default(),
            components: components::State::default(),
            settings: settings::State::default(),
        }
    }

    pub fn narrow(&self) -> bool {
        self.shell.narrow
    }

    pub fn act(&mut self, action: Action) {
        match action {
            Action::Open(page) => self.page = page,
            Action::AddItem => {
                self.dialog = Some(Dialog::Add {
                    name: String::new(),
                });
            }
            Action::AskRemove => self.dialog = self.items.selected.map(Dialog::Remove),
            Action::NewFile => {
                self.page = Page::Files;
                self.files.add();
            }
            Action::OpenFiles => {
                self.page = Page::Files;
                self.files.choose_files(&self.ctx);
            }
            Action::OpenFolder => {
                self.page = Page::Files;
                self.files.choose_folder(&self.ctx);
            }
            Action::SaveFile => {
                let ctx = self.ctx.clone();
                self.save_file(&ctx, false);
            }
        }
    }

    fn commands(&self) -> Vec<Command<Action>> {
        let mut all =
            vec![Command::new(Action::AddItem, "Actions", Icon::Plus, "Add item").keys("Ctrl N")];
        if let Some(item) = self.items.current() {
            let remove = Command::new(Action::AskRemove, "Actions", Icon::Trash, "Remove item");
            all.push(remove.note(&item.name));
        }
        for (action, icon, name) in [
            (Action::NewFile, Icon::Plus, "New file"),
            (Action::OpenFiles, Icon::File, "Open files"),
            (Action::OpenFolder, Icon::Folder, "Open folder"),
            (Action::SaveFile, Icon::Save, "Save file"),
        ] {
            all.push(Command::new(action, "Editor", icon, name));
        }
        for (page, title, icon) in Page::ALL {
            let name = format!("Go to {title}");
            all.push(Command::new(Action::Open(page), "Pages", icon, name));
        }
        all
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, key));
        if pressed(Key::K) {
            self.dialog = Some(Dialog::Palette(Finder::default()));
        }
        if pressed(Key::N) {
            self.act(match self.page {
                Page::Files => Action::NewFile,
                _ => Action::AddItem,
            });
        }
        if self.page == Page::Files {
            files::keys(self, ctx);
        }
        let numbers = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];
        for (key, (page, ..)) in numbers.into_iter().zip(Page::ALL) {
            if pressed(key) {
                self.page = page;
            }
        }
    }

    /// Returns the area the dialog covers.
    fn dialogs(&mut self, ctx: &egui::Context) -> Option<egui::Rect> {
        // Taken out, so that its content may change the app.
        let mut dialog = self.dialog.take()?;
        let (mut close, mut act, mut overwrite) = (false, None, false);
        let commands = self.commands();
        let width = match &dialog {
            Dialog::Palette(_) => 560.0,
            _ => 400.0,
        };
        let shown = widgets::dialog(ctx, width, |ui| match &mut dialog {
            Dialog::Palette(finder) => {
                act = finder.show(ui, &commands);
                close = act.is_some();
            }
            Dialog::Add { name } => {
                widgets::dialog_title(ui, "Add item");
                let edit = egui::TextEdit::singleline(name).desired_width(f32::INFINITY);
                let field = widgets::labelled(ui, "Name", edit);
                if !field.has_focus() && name.is_empty() {
                    field.request_focus();
                }
                let ready = !name.trim().is_empty();
                let answers = widgets::footer(
                    ui,
                    &[],
                    &[
                        Button::new("Cancel"),
                        Button::new("Add").primary().enabled(ready),
                    ],
                );
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if answers[1].clicked() || (enter && ready) {
                    self.items.add(name.trim());
                    self.toasts.success("Item added.", name.trim());
                    close = true;
                }
                close |= answers[0].clicked();
            }
            Dialog::Remove(at) => {
                let name = self.items.name(*at).to_owned();
                widgets::dialog_title(ui, &format!("Remove {name}?"));
                widgets::text(ui, "It is taken off the list. This cannot be undone.");
                let answers = widgets::footer(
                    ui,
                    &[],
                    &[Button::new("Cancel"), Button::new("Remove item").danger()],
                );
                if answers[1].clicked() {
                    self.items.remove(*at);
                    self.toasts.success("Item removed.", name);
                    close = true;
                }
                close |= answers[0].clicked();
            }
            Dialog::CloseFile(id) => {
                let name = self.files.doc(*id).map_or("", |doc| &doc.name);
                let title = format!("Close {name} without saving?");
                let about = "Its changes are lost.";
                let answer = ask(ui, &title, about, "Close without saving");
                if answer == Some(true) {
                    self.files.close(*id);
                }
                close = answer.is_some();
            }
            Dialog::Overwrite(id) => {
                let name = self.files.doc(*id).map_or("", |doc| &doc.name);
                let title = format!("Overwrite {name}?");
                let about = "Another program changed it since it was opened. Saving replaces that.";
                let answer = ask(ui, &title, about, "Overwrite");
                overwrite = answer == Some(true);
                close = answer.is_some();
            }
            Dialog::Quit => {
                let count = self.files.unsaved();
                let about = format!("Files with unsaved changes: {count}. The changes are lost.");
                let answer = ask(ui, "Close without saving?", &about, "Close without saving");
                if answer == Some(true) {
                    self.may_close = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                close = answer.is_some();
            }
        });
        if overwrite {
            self.save_file(ctx, true);
        }
        let area = shown.response.rect;
        if !close && !shown.should_close() {
            self.dialog = Some(dialog);
        }
        if let Some(action) = act {
            self.act(action);
        }
        Some(area)
    }
}

/// A question before something is lost. `true` is the button that does it.
fn ask(ui: &mut Ui, title: &str, about: &str, accept: &str) -> Option<bool> {
    widgets::dialog_title(ui, title);
    widgets::text(ui, about);
    let buttons = [Button::new("Cancel"), Button::new(accept).danger()];
    let answers = widgets::footer(ui, &[], &buttons);
    let pressed = answers.iter().position(egui::Response::clicked)?;
    Some(pressed == 1)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_files(&ctx);
        let closing = ctx.input(|i| i.viewport().close_requested());
        if closing && !self.may_close && self.files.unsaved() > 0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Some(Dialog::Quit);
        }
        self.shell.begin(&ctx, &self.theme);
        if self.dialog.is_none() {
            self.shortcuts(&ctx);
        }

        let entries = Page::ALL.map(|(page, title, icon)| Nav {
            page,
            title,
            icon,
            count: (page == Page::Items).then(|| self.items.len()),
            foot: page == Page::Settings,
        });
        if self.shell.sidebar(ui, "Template", &mut self.page, &entries) {
            self.dialog = Some(Dialog::Palette(Finder::default()));
        }

        let (page, mut act) = (self.page, None);
        self.shell.title_bar(ui, page.title(), |ui| {
            if page == Page::Items && ui.add(Button::new("Add item").icon(Icon::Plus)).clicked() {
                act = Some(Action::AddItem);
            }
            if page == Page::Files {
                act = files::actions(&self.files, ui);
            }
        });
        if let Some(action) = act {
            self.act(action);
        }

        let back = egui::Frame::new().fill(theme::palette(&ctx).background);
        egui::CentralPanel::default()
            .frame(back)
            .show(ui, |ui| match page {
                Page::Items => items::show(self, ui),
                Page::Files => files::show(self, ui),
                Page::Charts => charts::show(self, ui),
                Page::Components => components::show(self, ui),
                Page::Settings => settings::show(self, ui),
            });

        if let Some(action) = self.toasts.show(&ctx, self.dialog.is_some()) {
            self.act(action);
        }
        let covered = self.dialogs(&ctx);
        self.shell.end(&ctx, covered);
    }
}

#[cfg(test)]
mod tests {
    use egui_kit::egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;

    /// As Windows sends it.
    const CTRL: Modifiers = Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };

    fn start(width: f32) -> Harness<'static, App> {
        let mut harness = Harness::builder()
            .with_size([width, 720.0])
            .build_eframe(|creation| App::new(creation));
        harness.step();
        harness
    }

    fn click(harness: &mut Harness<'_, App>, label: &str) {
        harness.get_by_label(label).click();
        harness.step();
        harness.step();
    }

    #[test]
    fn every_page_draws_wide_and_narrow() {
        for width in [1180.0, 820.0] {
            let mut harness = start(width);
            for (page, title, _) in Page::ALL {
                click(&mut harness, title);
                assert_eq!(harness.state().page, page);
            }
        }
    }

    #[test]
    fn an_item_is_added_and_removed() {
        let mut harness = start(1180.0);
        let before = harness.state().items.len();
        click(&mut harness, "Add item");
        harness.state_mut().dialog = Some(Dialog::Add {
            name: "Fresh".to_owned(),
        });
        harness.step();
        click(&mut harness, "Add");
        assert_eq!(harness.state().items.len(), before + 1);
        assert!(harness.state().dialog.is_none());
        assert_eq!(harness.state().toasts.len(), 1);
        harness.state_mut().act(Action::AskRemove);
        // A new dialog measures itself in its first frame.
        harness.step();
        harness.step();
        click(&mut harness, "Remove item");
        assert_eq!(harness.state().items.len(), before);
    }

    fn key(harness: &mut Harness<'_, App>, modifiers: Modifiers, key: Key) {
        harness.key_press_modifiers(modifiers, key);
        harness.step();
        harness.step();
    }

    fn text(harness: &Harness<'_, App>) -> String {
        harness.state().files.current().unwrap().text.clone()
    }

    #[test]
    fn a_file_is_typed_undone_searched_and_closed() {
        let mut harness = start(1180.0);
        harness.state_mut().act(Action::NewFile);
        harness.step();
        let editor = harness.get_by_role_and_label(Role::MultilineTextInput, "untitled-1.txt");
        editor.focus();
        harness.step();
        harness.event(egui::Event::Text("(".to_owned()));
        harness.step();
        harness.event(egui::Event::Text("one".to_owned()));
        harness.step();
        assert_eq!(text(&harness), "(one)");
        key(&mut harness, Modifiers::NONE, Key::ArrowLeft);
        key(
            &mut harness,
            Modifiers::ALT | Modifiers::SHIFT,
            Key::ArrowDown,
        );
        assert_eq!(text(&harness), "(one)\n(one)");
        key(&mut harness, CTRL, Key::Z);
        assert_eq!(text(&harness), "(one)");
        key(&mut harness, Modifiers::NONE, Key::Tab);
        assert_eq!(text(&harness), "(on    e)");

        key(&mut harness, CTRL, Key::H);
        harness.event(egui::Event::Text("on    e".to_owned()));
        harness.step();
        harness.step();
        harness.get_by_label("1 of 1");
        click(&mut harness, "Replace all");
        assert_eq!(text(&harness), "()");

        key(&mut harness, CTRL, Key::W);
        assert!(harness.state().dialog.is_some());
        harness.step();
        click(&mut harness, "Close without saving");
        assert_eq!(harness.state().files.current().unwrap().name, "example.rs");
    }

    #[test]
    fn the_palette_opens_a_page() {
        let mut harness = start(1180.0);
        harness.key_press_modifiers(CTRL, Key::K);
        harness.step();
        harness.step();
        harness.event(egui::Event::Text("settings".to_owned()));
        harness.step();
        harness.step();
        key(&mut harness, Modifiers::NONE, Key::Enter);
        assert_eq!(harness.state().page, Page::Settings);
        assert!(harness.state().dialog.is_none());
    }
}
