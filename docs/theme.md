# Themes and preferences

PLFIN ships with two coordinated themes built from the same semantic color
tokens and sharp, flat geometry:

- **Paper** — Catppuccin Latte: cool light layers, lavender-gray ink, a
  paper-toned sidebar, and periwinkle-blue accents. This is the default theme.
- **Ink** — Catppuccin Mocha: deep plum-charcoal layers, soft lavender-white
  text, and periwinkle-blue accents.

Status colors come straight from each flavor's red, green, and yellow accents.
Latte keeps its official accent fills while using deepened text accents so
small labels and badges stay readable on light surfaces.

Switch between them with the **theme** control at the bottom of the sidebar.
The choice is saved immediately.

## Preferences file

PLFIN reads `prefs.toml` from its data directory. On first run it creates a
template file there. All keys are optional; unspecified values fall back to the
built-in defaults. Unknown keys are ignored.

Data directory examples:

- Linux: `~/.local/share/plfin/prefs.toml`
- macOS: `~/Library/Application Support/com.plfin.PLFIN/prefs.toml`
- Windows: `%APPDATA%\plfin\PLFIN\data\prefs.toml`

```toml
theme = "paper" # "paper" or "ink"
zoom = 100
```

Theme names are case-insensitive. The sidebar buttons and zoom controls update
this file automatically. Legacy `[colors]` and `[palette]` sections are ignored;
PLFIN now uses only the two built-in themes.

## Zoom

`zoom` defaults to `100`, is clamped to `80..=300`, persisted across sessions,
and updated automatically by the sidebar zoom controls. Zoom buttons step by
10% and **reset** returns to 100%.

Keyboard shortcuts: **Ctrl/Cmd + +** or **Ctrl/Cmd + =** zoom in,
**Ctrl/Cmd + -** zoom out, **Ctrl/Cmd + 0** reset (numpad keys work too).
