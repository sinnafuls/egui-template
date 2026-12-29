<p align="center">
  <img src="template/assets/app-icon.svg" alt="" width="80">
</p>

<h1 align="center">egui-template</h1>

<p align="center">
  <strong>Start with the app, not the boilerplate.</strong><br>
  Design tokens, components and a starter app for Windows desktop apps in Rust and egui.
</p>

<p align="center">
  <a href="https://github.com/sinnafuls/egui-template/actions/workflows/ci.yml"><img src="https://github.com/sinnafuls/egui-template/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c8c8cc?style=flat&colorA=222222" alt="Windows 10 and 11">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-DEA584?style=flat&colorA=222222&logo=rust&logoColor=white" alt="Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-3FB950?style=flat&colorA=222222" alt="Licence: GPL-3.0"></a>
</p>

<p align="center">
  <a href="#try-it">Try it</a> ·
  <a href="#at-a-glance">At a glance</a> ·
  <a href="#start-your-own-app">Start your own app</a> ·
  <a href="#the-editor">The editor</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#contributing">Contributing</a>
</p>

---

A small library, `egui-kit`, and an app built with it to copy from. The look comes from
[Suigin](https://github.com/sinnafuls/suigin), the curve graph from [Suzu](https://github.com/sinnafuls/suzu).

> [!NOTE]
> Windows only: the app draws its own title bar and talks to Windows about dragging, resizing and snapping.

## Try it

You need Windows 10 or 11 (x64), [Rust](https://rustup.rs) 1.95 or later, and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/sinnafuls/egui-template.git
cd egui-template
cargo run --release -p template
```

## At a glance

| | |
|---|---|
| **Tokens** | Five colours make a theme and the rest is derived. Five themes, dark and light, tested for contrast. |
| **Window** | Title bar, sidebar that collapses when narrow, side panel and action bar. |
| **Controls** | Buttons, fields, switches, check boxes, drop-downs, sliders, numbers to drag or type, segmented choices. |
| **Lists** | Tables, trees, tabs, document tabs, badges, status and empty pages. |
| **Editor** | Colours for nine languages, minimap, find and replace, and marks for problems. |
| **Charts** | Lines with values on hover, a curve shaped by dragging points, sparklines. |
| **Command palette** | Ctrl+K searches everything the app can do. |
| **Toasts** | Stack in the corner, open on hover, and stay when they matter. |
| **Icons** | 49 line icons, tinted to the theme and sharp at any scale. |
| **Accessible** | Works from the keyboard with visible focus, and names its controls for screen readers. |

## Start your own app

1. Copy the `template` folder. In its `Cargo.toml`, delete the `[lints]` section and take the kit from here:
   ```toml
   egui-kit = { git = "https://github.com/sinnafuls/egui-template" }
   ```
   Or keep the whole repository and change `template` in place, if you want to change the kit too.
2. Change the name in `main.rs` and `app.rs`, and the window icon in `assets/app-icon.svg`.
3. Add a page: a file in `src/pages` with a `State` and a `show`, then a `Page` variant and its line in `Page::ALL`.
   The sidebar, Ctrl+1 and on, and the palette pick it up.

The **Components** page shows the parts, and `template/src/pages/components.rs` is the place to copy from.

| To add | Do this |
|---|---|
| A theme | A line in `PRESETS` in `src/theme.rs`. A test tells you if it is hard to read. |
| An icon | A 16 by 16 SVG in `assets/icons` and a line in the `icons!` list |
| A language | A `static` [`Language`](src/editor/language.rs): keywords, comments, strings. No code. |
| A command | A variant of `Action`, its arm in `App::act` and a line in `App::commands` |

## The editor

```rust
if self.editor.show(ui, "config.toml", &mut self.text).changed() {
    self.editor.problems = check(&self.text); // Underlined, with the message on hover.
}
```

| Keys | |
|---|---|
| Ctrl+F, Ctrl+H, Ctrl+G | Find, replace, go to line |
| Ctrl+/ | Comment the lines out or back in |
| Tab, Shift+Tab | Indent and outdent the selected lines |
| Alt+Up, Alt+Down | Move the lines. With Shift, copy them. |
| Ctrl+X, Ctrl+C | Cut or copy the line when nothing is selected |
| Ctrl+Enter | A new line below |

It has one cursor, no folding and no language server. It lays the whole text out, so it suits files up to a few
thousand lines; the template opens files up to 2 MB.

## Documentation

| Page | What is in it |
|---|---|
| [Design](DESIGN.md) | Layout, sizes, colour, type, behaviour, wording and snippets |
| [`src`](src) | The kit. Each file says at its top what it holds. |
| [`template`](template) | The app: a list, the editor, charts, the components and settings |

## Contributing

Bug reports and pull requests are welcome in
[issues](https://github.com/sinnafuls/egui-template/issues) and
[pull requests](https://github.com/sinnafuls/egui-template/pulls). Before you open a pull request, run:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

## Licence

[GPL-3.0](LICENSE). An app you share that is built on this must be under the GPL as well. The font, Hanken Grotesk, is
under the [SIL Open Font License](assets/fonts/OFL.txt); ship that file with your app.
