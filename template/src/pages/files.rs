//! A code editor with a folder tree and tabs. Files are read on another
//! thread, whose results arrive in [`State::poll`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use egui_kit::editor::{Editor, Language};
use egui_kit::egui::{self, Key, Modifiers, Ui};
use egui_kit::extra::{self, DocTab};
use egui_kit::icons::Icon;
use egui_kit::theme::Type;
use egui_kit::widgets::{self, Button};

use crate::app::{Action, App, Dialog};

/// The editor lays out the whole text, so there is a limit.
const LARGEST: usize = 2 * 1024 * 1024;

/// How a file is written on disk. The editor sees neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Format {
    mark: bool,
    windows_lines: bool,
}

pub struct Doc {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub name: String,
    pub text: String,
    /// The text as last read or written.
    saved: String,
    format: Format,
    editor: Editor,
}

impl Doc {
    fn new(id: u64, name: &str, text: String) -> Self {
        Self {
            id,
            path: None,
            name: name.to_owned(),
            saved: text.clone(),
            text,
            format: Format::default(),
            editor: Editor::new(Language::of(Path::new(name))),
        }
    }

    pub fn unsaved(&self) -> bool {
        self.text != self.saved
    }
}

struct Loaded {
    path: PathBuf,
    text: String,
    format: Format,
}

/// Folders first, then by name.
type Listing = Vec<(PathBuf, bool)>;

enum Done {
    File(Result<Loaded, String>),
    Folder(PathBuf),
    Listed(PathBuf, Listing),
    SaveAs(u64, PathBuf),
}

pub struct State {
    docs: Vec<Doc>,
    current: usize,
    folder: Option<PathBuf>,
    /// The folders that are open in the tree, and what is in them.
    open: BTreeMap<PathBuf, Listing>,
    next: u64,
    sender: Sender<Done>,
    results: Receiver<Done>,
}

impl Default for State {
    fn default() -> Self {
        let (sender, results) = channel();
        let example = include_str!("files.rs").replace("\r\n", "\n");
        Self {
            docs: vec![Doc::new(0, "example.rs", example)],
            current: 0,
            folder: None,
            open: BTreeMap::new(),
            next: 1,
            sender,
            results,
        }
    }
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

fn decode(bytes: Vec<u8>) -> Result<(String, Format), &'static str> {
    if bytes.len() > LARGEST {
        return Err("It is larger than 2 MB.");
    }
    let text = String::from_utf8(bytes).map_err(|_| "It is not UTF-8 text.")?;
    let (mark, text) = match text.strip_prefix('\u{feff}') {
        Some(rest) => (true, rest.to_owned()),
        None => (false, text),
    };
    // Mixed line endings are kept as they are.
    let windows = text.matches("\r\n").count();
    let windows_lines = windows > 0 && windows == text.matches('\n').count();
    let format = Format {
        mark,
        windows_lines,
    };
    if windows_lines {
        return Ok((text.replace("\r\n", "\n"), format));
    }
    Ok((text, format))
}

fn encode(text: &str, format: Format) -> Vec<u8> {
    let mut out = String::new();
    if format.mark {
        out.push('\u{feff}');
    }
    if format.windows_lines {
        out.push_str(&text.replace('\n', "\r\n"));
    } else {
        out.push_str(text);
    }
    out.into_bytes()
}

fn load(path: PathBuf) -> Result<Loaded, String> {
    let name = file_name(&path);
    let size = std::fs::metadata(&path).map_err(|e| format!("{name}: {e}"))?;
    if size.len() > LARGEST as u64 {
        return Err(format!("{name}: It is larger than 2 MB."));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
    let (text, format) = decode(bytes).map_err(|why| format!("{name}: {why}"))?;
    Ok(Loaded { path, text, format })
}

fn list(folder: &Path) -> Listing {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Listing = entries
        .map(|entry| (entry.path(), entry.path().is_dir()))
        .filter(|(path, _)| path.file_name().is_none_or(|name| name != ".git"))
        .collect();
    all.sort_by_cached_key(|(path, folder)| (!folder, file_name(path).to_lowercase()));
    all
}

impl State {
    /// Runs `work` on another thread. The result wakes the window.
    fn run(&self, ctx: &egui::Context, work: impl FnOnce() -> Vec<Done> + Send + 'static) {
        let (sender, ctx) = (self.sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            for done in work() {
                // The window may be gone.
                let _ = sender.send(done);
            }
            ctx.request_repaint();
        });
    }

    pub fn choose_files(&self, ctx: &egui::Context) {
        self.run(ctx, || {
            let paths = rfd::FileDialog::new().pick_files().unwrap_or_default();
            paths.into_iter().map(|p| Done::File(load(p))).collect()
        });
    }

    pub fn choose_folder(&self, ctx: &egui::Context) {
        self.run(ctx, || {
            let path = rfd::FileDialog::new().pick_folder();
            path.map(Done::Folder).into_iter().collect()
        });
    }

    fn list(&self, ctx: &egui::Context, folder: PathBuf) {
        self.run(ctx, move || {
            let listing = list(&folder);
            vec![Done::Listed(folder, listing)]
        });
    }

    fn open_file(&mut self, ctx: &egui::Context, path: PathBuf) {
        match self.position(&path) {
            Some(at) => self.current = at,
            None => self.run(ctx, move || vec![Done::File(load(path))]),
        }
    }

    fn position(&self, path: &Path) -> Option<usize> {
        let same = |doc: &Doc| doc.path.as_deref() == Some(path);
        self.docs.iter().position(same)
    }

    pub fn add(&mut self) {
        let name = format!("untitled-{}.txt", self.next);
        self.push(Doc::new(self.next, &name, String::new()));
    }

    fn push(&mut self, doc: Doc) {
        self.next += 1;
        self.docs.push(doc);
        self.current = self.docs.len() - 1;
    }

    pub fn current(&self) -> Option<&Doc> {
        self.docs.get(self.current)
    }

    pub fn doc(&self, id: u64) -> Option<&Doc> {
        self.docs.iter().find(|doc| doc.id == id)
    }

    pub fn close(&mut self, id: u64) {
        let Some(at) = self.docs.iter().position(|doc| doc.id == id) else {
            return;
        };
        self.docs.remove(at);
        if at < self.current || self.current >= self.docs.len() {
            self.current = self.current.saturating_sub(1);
        }
    }

    pub fn unsaved(&self) -> usize {
        self.docs.iter().filter(|doc| doc.unsaved()).count()
    }
}

impl App {
    /// Takes what other threads have finished.
    pub fn poll_files(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.files.results.try_recv() {
            match done {
                Done::File(Ok(file)) => {
                    if let Some(at) = self.files.position(&file.path) {
                        self.files.current = at;
                        continue;
                    }
                    let name = file_name(&file.path);
                    let mut doc = Doc::new(self.files.next, &name, file.text);
                    doc.path = Some(file.path);
                    doc.format = file.format;
                    self.files.push(doc);
                }
                Done::File(Err(why)) => self.toasts.error("Could not open the file.", why),
                Done::Folder(path) => {
                    self.files.open.clear();
                    self.files.list(ctx, path.clone());
                    self.files.folder = Some(path);
                }
                Done::Listed(path, listing) => drop(self.files.open.insert(path, listing)),
                Done::SaveAs(id, path) => {
                    if self.files.position(&path).is_some() {
                        let why = "Close its tab first, or choose another name.";
                        self.toasts.error("That file is already open.", why);
                        continue;
                    }
                    self.write(id, path);
                }
            }
        }
    }

    /// Saves the open document. `force` overwrites what another program wrote.
    pub fn save_file(&mut self, ctx: &egui::Context, force: bool) {
        let Some(doc) = self.files.current() else {
            return;
        };
        let (id, name) = (doc.id, doc.name.clone());
        let Some(path) = doc.path.clone() else {
            self.files.run(ctx, move || {
                let path = rfd::FileDialog::new().set_file_name(name).save_file();
                path.map(|path| Done::SaveAs(id, path))
                    .into_iter()
                    .collect()
            });
            return;
        };
        let ours = encode(&doc.saved, doc.format);
        let changed = std::fs::read(&path).is_ok_and(|theirs| theirs != ours);
        if changed && !force {
            self.dialog = Some(Dialog::Overwrite(id));
            return;
        }
        self.write(id, path);
    }

    fn write(&mut self, id: u64, path: PathBuf) {
        let Some(doc) = self.files.docs.iter_mut().find(|doc| doc.id == id) else {
            return;
        };
        if let Err(why) = std::fs::write(&path, encode(&doc.text, doc.format)) {
            self.toasts
                .error("Could not save the file.", why.to_string());
            return;
        }
        doc.saved.clone_from(&doc.text);
        doc.name = file_name(&path);
        doc.editor.language = Language::of(&path);
        doc.path = Some(path);
        self.toasts.success("Saved.", &doc.name);
    }

    pub fn close_file(&mut self, id: u64) {
        match self.files.doc(id) {
            Some(doc) if doc.unsaved() => self.dialog = Some(Dialog::CloseFile(id)),
            _ => self.files.close(id),
        }
    }
}

pub fn keys(app: &mut App, ctx: &egui::Context) {
    let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, key));
    if pressed(Key::S) {
        app.save_file(ctx, false);
    }
    if pressed(Key::O) {
        app.files.choose_files(ctx);
    }
    if pressed(Key::W)
        && let Some(doc) = app.files.current()
    {
        app.close_file(doc.id);
    }
}

pub fn actions(files: &State, ui: &mut Ui) -> Option<Action> {
    let mut act = None;
    let changed = files.current().is_some_and(Doc::unsaved);
    if ui.add(Button::new("Open").icon(Icon::File)).clicked() {
        act = Some(Action::OpenFiles);
    }
    let save = Button::new("Save").icon(Icon::Save).enabled(changed);
    if ui.add(save).clicked() {
        act = Some(Action::SaveFile);
    }
    act
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    // The status line of the editor stays readable.
    app.toasts.foot = 24.0;
    if !app.narrow() {
        let p = widgets::palette(ui);
        let frame = egui::Frame::new().fill(p.surface).inner_margin(8);
        egui::Panel::left("folder")
            .default_size(220.0)
            .size_range(160.0..=400.0)
            .frame(frame)
            .show(ui, |ui| tree(&mut app.files, ui));
    }
    let frame = egui::Frame::new();
    let mut close = None;
    egui::CentralPanel::default().frame(frame).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let files = &mut app.files;
        if files.docs.is_empty() {
            let about = "Open a file, or press Ctrl+N for a new one.";
            extra::empty(ui, Icon::File, "No open files", about, |ui| {
                if ui.add(Button::new("Open files").primary()).clicked() {
                    files.choose_files(&ctx);
                }
            });
            return;
        }
        let tabs: Vec<DocTab<'_>> = files
            .docs
            .iter()
            .map(|doc| DocTab {
                name: &doc.name,
                unsaved: doc.unsaved(),
            })
            .collect();
        let mut current = files.current;
        close = extra::doc_tabs(ui, &mut current, &tabs).map(|at| files.docs[at].id);
        files.current = current;
        if let Some(doc) = files.docs.get_mut(current) {
            // Names can repeat; the number of the document cannot.
            ui.push_id(doc.id, |ui| doc.editor.show(ui, &doc.name, &mut doc.text));
        }
    });
    if let Some(id) = close {
        app.close_file(id);
    }
}

fn tree(files: &mut State, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let Some(folder) = files.folder.clone() else {
        widgets::hint(ui, "Open a folder to browse its files here.");
        if ui
            .add(Button::new("Open folder").icon(Icon::Folder))
            .clicked()
        {
            files.choose_folder(&ctx);
        }
        return;
    };
    ui.horizontal(|ui| {
        let name = Type::Strong.text(file_name(&folder));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let other = Button::only(Icon::Folder, "Open another folder");
            if ui.add(other).clicked() {
                files.choose_folder(&ctx);
            }
            if ui.add(Button::only(Icon::Refresh, "Refresh")).clicked() {
                for open in files.open.keys() {
                    files.list(&ctx, open.clone());
                }
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(name).truncate());
            });
        });
    });
    let mut rows = Vec::new();
    flatten(&files.open, &folder, 0, &mut rows);
    let current = files.current().and_then(|doc| doc.path.clone());
    let mut chosen = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show_rows(ui, 24.0, rows.len(), |ui, shown| {
            for (path, folder, depth) in &rows[shown] {
                let open = folder.then(|| files.open.contains_key(path));
                let icon = if *folder { Icon::Folder } else { Icon::File };
                let on = current.as_ref() == Some(path);
                let name = file_name(path);
                let row = ui.push_id(path, |ui| {
                    extra::tree_row(ui, &name, icon, *depth, open, on)
                });
                if row.inner.clicked() {
                    chosen = Some((path.clone(), open));
                }
            }
        });
    match chosen {
        Some((path, Some(true))) => drop(files.open.remove(&path)),
        Some((path, Some(false))) => files.list(&ctx, path),
        Some((path, None)) => files.open_file(&ctx, path),
        None => {}
    }
}

fn flatten(
    open: &BTreeMap<PathBuf, Listing>,
    folder: &Path,
    depth: usize,
    rows: &mut Vec<(PathBuf, bool, usize)>,
) {
    for (path, is_folder) in open.get(folder).into_iter().flatten() {
        rows.push((path.clone(), *is_folder, depth));
        if *is_folder {
            flatten(open, path, depth + 1, rows);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_goes_back_as_it_came() {
        for bytes in ["a\r\nb\r\n", "\u{feff}a\nb", "a\r\nb\n", "", "é"] {
            let (text, format) = decode(bytes.as_bytes().to_vec()).unwrap();
            assert_eq!(encode(&text, format), bytes.as_bytes(), "{bytes:?}");
        }
        assert_eq!(decode(b"a\r\nb".to_vec()).unwrap().0, "a\nb");
        assert!(decode(vec![0xff, 0xfe]).is_err());
        assert!(decode(vec![b'a'; LARGEST + 1]).is_err());
    }
}
