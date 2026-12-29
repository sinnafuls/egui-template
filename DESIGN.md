# Design

Dense, quiet and flat. The content carries the colour; the frame stays out of the way.

## Layout

```
+---------+--------------------------------------+
| mark    | Page title          actions   _ [] x |  40
| search  +--------------------------+-----------+
| page    | search                   | details   |
| page    | table                    | of the    |
|         |                          | selection |
|         +--------------------------+-----------+
| settings| what is selected         [ Primary ] |  48
+---------+--------------------------------------+
  168                                     272
```

| Token | Points | | Token | Points |
|---|---|---|---|---|
| `TITLE_BAR` | 40 | | `CONTROL` (every button and field) | 28 |
| `SIDEBAR` | 168 | | `TABLE_ROW` | 32 |
| `SIDEBAR_COLLAPSED` | 48 | | `TABLE_HEADER` | 28 |
| `SIDE_PANEL` | 272 | | `SETTING_ROW` | 40 |
| `ACTION_BAR` | 48 | | `ICON` | 16 |

- Below 1000 wide (`NARROW`) the sidebar shows icons only and the side panel goes away.
- Page margin 16. Settings and forms are at most 720 wide.
- Radii: check box 4, control 6, card 8, dialog 10.
- Depth comes from a 1 px border and a slightly lighter surface. No shadows, no gradients.

## Colour

A theme is five colours: background, surface, text, accent, border. `Palette` mixes the rest from them, so a new theme
needs no other choices.

| Colour | Made from | Used for |
|---|---|---|
| `text2` | 82 % text | Table cells, icons |
| `text3` | 65 % text | Hints, placeholders, counts |
| `selected` | 12 % text | Selected row, current page, hovered button |
| `raised` | 9 % text | Behind pictures |
| `hover` | 6 % text | Hovered row |
| `row_line` | 62 % border | Lines between rows |

- One filled (`primary`) button in a view. The accent marks that, focus and what is on; nothing else.
- Success, warning and error always come with an icon and words, never colour alone.
- A test holds every theme to a contrast of 7 for text and 4.5 for the accent and the status colours.

## Type

Hanken Grotesk, whose digits all have one width, so columns line up.

| Style | Size | Weight | For |
|---|---|---|---|
| `FirstRun` | 20 | 600 | A welcome screen |
| `Dialog` | 15 | 600 | Dialog and panel titles |
| `Page` | 14 | 600 | Page titles |
| `Strong` | 13 | 500 | Buttons, names, section titles |
| `Body` | 13 | 400 | Everything else |
| `Secondary` | 12 | 400 | Hints, table headers |

## Behaviour

- **Settings apply at once.** There is no Save button.
- **Toasts** report what happened. Plain news leaves after 5 seconds, but not under the pointer or while another window
  is in use. Warnings, errors and anything with a button stay. Set `toasts.foot` when a page has a bar at its foot.
- **Dialogs** ask before something is lost. The button says what it does: "Remove item", not "OK".
- **Keyboard:** Ctrl+K searches everything, Ctrl+1 and on open pages, Tab goes left to right, focus is always visible.
- **Motion** is 100 to 150 ms and off when Windows animations are off.
- **Long lists** draw only the rows on screen (`show_rows`).
- **Never block the frame.** Do slow work on another thread and call `ctx.request_repaint()` when it is done.

## Wording

Sentence case. Short and plain. A message says what happened, then what to do: "Could not start." "Check the
settings." A menu item or button that opens a question ends in an ellipsis.

## Snippets

```rust
// A graph. `log()` suits frequencies, and `chart::curve` lets the user drag its points.
let x = Axis::new(0.0..=24.0, &[(0.0, "0"), (12.0, "12"), (24.0, "24")]);
let y = Axis::new(0.0..=100.0, &[(0.0, "0"), (50.0, "50"), (100.0, "100")]);
chart::chart(ui, "Use over a day", 220.0, &x, &y, &series);

// A page with nothing on it yet.
extra::empty(ui, Icon::File, "No open files", "Open one to start.", |ui| {
    ui.add(Button::new("Open files").primary());
});

// A button that shows it is working and ignores clicks meanwhile.
if ui.add(Button::new("Save").primary().busy(saving)).clicked() { save(); }

// A card of settings.
section(ui, "General", |ui| {
    flag(ui, "Start with Windows", "Opens in the tray.", &mut settings.autostart);
    optional(ui, ("Limit", ""), &mut settings.limit, 20, 1..=100, " items");
});

// Toasts, with a button that hands an action back to the app.
app.toasts.success("Saved.", "");
app.toasts.push(Toast::new(Tone::Error, "Sign-in expired.", "").action("Sign in", Action::SignIn));

// A dialog. `should_close` covers Escape and a click outside.
let shown = widgets::dialog(ctx, 400.0, |ui| {
    widgets::dialog_title(ui, "Remove item?");
    widgets::footer(ui, &[], &[Button::new("Cancel"), Button::new("Remove item").danger()])
});
```

An icon is a 16 by 16 SVG in `assets/icons` that draws with `currentColor` and 1.4 px lines, plus a line in the
`icons!` list.
