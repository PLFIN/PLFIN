use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, AtomicU8, Ordering};

use iced::theme::Palette;
use iced::widget::pick_list as pl;
use iced::widget::scrollable as sl;
use iced::widget::text_input as ti;
use iced::widget::{button, checkbox, container, rule, slider, text, toggler};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector};

// ---------------------------------------------------------------------------
// Zoom
// ---------------------------------------------------------------------------

static ZOOM_PERCENT: AtomicU16 = AtomicU16::new(100);

pub fn set_zoom(percent: u16) {
    ZOOM_PERCENT.store(percent.clamp(80, 300), Ordering::Relaxed);
}

#[must_use]
pub fn zoom_percent() -> u16 {
    ZOOM_PERCENT.load(Ordering::Relaxed)
}

/// Scale a base font size by the current interface zoom.
#[must_use]
pub fn sz(base: f32) -> f32 {
    base * zoom_percent() as f32 / 100.0
}

// ---------------------------------------------------------------------------
// Appearance mode and prefs.toml
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ThemeMode {
    Ink = 1,
    #[default]
    Paper = 0,
}

impl ThemeMode {
    pub const ALL: [Self; 2] = [Self::Ink, Self::Paper];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Paper => "paper",
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Ink => "Ink",
            Self::Paper => "Paper",
        }
    }

    #[must_use]
    pub fn from_key(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("ink") {
            Some(Self::Ink)
        } else if value.eq_ignore_ascii_case("paper") {
            Some(Self::Paper)
        } else {
            None
        }
    }

    #[must_use]
    pub fn palette(self) -> Colors {
        match self {
            Self::Ink => ink(),
            Self::Paper => paper(),
        }
    }
}

static THEME_MODE: AtomicU8 = AtomicU8::new(ThemeMode::Paper as u8);

#[must_use]
pub fn current_theme_mode() -> ThemeMode {
    match THEME_MODE.load(Ordering::Relaxed) {
        1 => ThemeMode::Ink,
        _ => ThemeMode::Paper,
    }
}

pub fn set_theme_mode(mode: ThemeMode) {
    THEME_MODE.store(mode as u8, Ordering::Relaxed);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferences {
    pub theme: ThemeMode,
    pub zoom: u16,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: ThemeMode::default(),
            zoom: 100,
        }
    }
}

#[must_use]
pub fn prefs_path() -> PathBuf {
    crate::app::App::data_dir().join("prefs.toml")
}

pub fn load_preferences(path: impl AsRef<Path>) -> Result<Preferences, String> {
    let path = path.as_ref();
    if !path.exists() {
        write_default_preferences(path).map_err(|e| e.to_string())?;
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_preferences(&text)
}

pub fn parse_preferences(text: &str) -> Result<Preferences, String> {
    let table = toml::from_str::<toml::Table>(text).map_err(|e| e.to_string())?;
    let theme = table
        .get("theme")
        .and_then(toml::Value::as_str)
        .and_then(ThemeMode::from_key)
        .unwrap_or_default();
    let zoom = table
        .get("zoom")
        .and_then(|v| {
            v.as_integer().map(|i| i.clamp(80, 300) as u16).or_else(|| {
                v.as_float()
                    .filter(|f| f.is_finite())
                    .map(|f| f.clamp(80.0, 300.0) as u16)
            })
        })
        .unwrap_or(100);
    Ok(Preferences { theme, zoom })
}

pub fn save_preferences(prefs: Preferences, path: impl AsRef<Path>) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let zoom = prefs.zoom.clamp(80, 300);
    let text = format!(
        "# PLFIN preferences.\n\
         # File location: <PLFIN data dir>/prefs.toml\n\
         # All values are optional. Unknown keys are ignored.\n\
         #\n\
         # theme: \"paper\" (Catppuccin Latte) or \"ink\" (Catppuccin Mocha)\n\
         \n\
         theme = \"{}\"\n\
         zoom = {}\n",
        prefs.theme.key(),
        zoom
    );
    crate::utils::write_private_file(path, text.as_bytes()).map_err(|e| e.to_string())
}

pub fn write_default_preferences(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::utils::write_private_file(path, DEFAULT_PREFS_TOML.as_bytes())
}

pub fn apply_preferences(prefs: Preferences) {
    set_zoom(prefs.zoom.clamp(80, 300));
    set_theme_mode(prefs.theme);
}

pub const DEFAULT_PREFS_TOML: &str = r#"# PLFIN preferences.
# File location: <PLFIN data dir>/prefs.toml
# All values are optional. Unknown keys are ignored.
#
# theme: "paper" (Catppuccin Latte) or "ink" (Catppuccin Mocha)
# zoom = 100

theme = "paper"
zoom = 100
"#;

// ---------------------------------------------------------------------------
// Color tokens (Paper and Ink share the same semantic roles)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub input_bg: Color,
    pub sidebar: Color,
    pub sidebar_text: Color,
    pub sidebar_muted: Color,
    pub sidebar_active: Color,
    pub sidebar_accent: Color,
    pub sidebar_border: Color,
    pub border: Color,
    pub border_hi: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub primary: Color,
    pub primary_hi: Color,
    pub primary_text: Color,
    pub primary_soft: Color,
    pub accent_text: Color,
    pub success: Color,
    pub success_text: Color,
    pub success_soft: Color,
    pub warning: Color,
    pub warning_text: Color,
    pub warning_soft: Color,
    pub danger: Color,
    pub danger_text: Color,
    pub danger_soft: Color,
    pub shadow: Color,
    pub backdrop: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

pub fn paper() -> Colors {
    // Catppuccin Latte. Accent fills stay official Latte pastels; text accents
    // are deepened just enough to keep small labels readable on light layers.
    Colors {
        bg: rgb(0xEF, 0xF1, 0xF5),
        surface: rgb(0xE6, 0xE9, 0xEF),
        surface_alt: rgb(0xDC, 0xE0, 0xE8),
        input_bg: rgb(0xEF, 0xF1, 0xF5),
        sidebar: rgb(0xDC, 0xE0, 0xE8),
        sidebar_text: rgb(0x4C, 0x4F, 0x69),
        sidebar_muted: rgb(0x5C, 0x5F, 0x77),
        sidebar_active: rgb(0xCC, 0xD0, 0xDA),
        sidebar_accent: rgb(0x12, 0x4E, 0xC2),
        sidebar_border: rgb(0xBC, 0xC0, 0xCC),
        border: rgb(0xBC, 0xC0, 0xCC),
        border_hi: rgb(0xAC, 0xB0, 0xBE),
        text: rgb(0x4C, 0x4F, 0x69),
        muted: rgb(0x55, 0x58, 0x70),
        faint: rgb(0x5C, 0x5F, 0x77),
        primary: rgb(0x1E, 0x66, 0xF5),
        primary_hi: rgb(0x17, 0x57, 0xD4),
        primary_text: rgb(0xEF, 0xF1, 0xF5),
        primary_soft: rgba(0x1E, 0x66, 0xF5, 0.12),
        accent_text: rgb(0x12, 0x4E, 0xC2),
        success: rgb(0x40, 0xA0, 0x2B),
        success_text: rgb(0x1F, 0x6A, 0x17),
        success_soft: rgba(0x40, 0xA0, 0x2B, 0.10),
        warning: rgb(0xDF, 0x8E, 0x1D),
        warning_text: rgb(0x7C, 0x4A, 0x00),
        warning_soft: rgba(0xDF, 0x8E, 0x1D, 0.10),
        danger: rgb(0xD2, 0x0F, 0x39),
        danger_text: rgb(0xB6, 0x0D, 0x31),
        danger_soft: rgba(0xD2, 0x0F, 0x39, 0.08),
        shadow: rgba(0x4C, 0x4F, 0x69, 0.14),
        backdrop: rgba(0x4C, 0x4F, 0x69, 0.45),
    }
}

pub fn ink() -> Colors {
    // Catppuccin Mocha.
    Colors {
        bg: rgb(0x1E, 0x1E, 0x2E),
        surface: rgb(0x18, 0x18, 0x25),
        surface_alt: rgb(0x31, 0x32, 0x44),
        input_bg: rgb(0x11, 0x11, 0x1B),
        sidebar: rgb(0x11, 0x11, 0x1B),
        sidebar_text: rgb(0xCD, 0xD6, 0xF4),
        sidebar_muted: rgb(0xA6, 0xAD, 0xC8),
        sidebar_active: rgb(0x31, 0x32, 0x44),
        sidebar_accent: rgb(0x89, 0xB4, 0xFA),
        sidebar_border: rgb(0x45, 0x47, 0x5A),
        border: rgb(0x45, 0x47, 0x5A),
        border_hi: rgb(0x58, 0x5B, 0x70),
        text: rgb(0xCD, 0xD6, 0xF4),
        muted: rgb(0xBA, 0xC2, 0xDE),
        faint: rgb(0xA6, 0xAD, 0xC8),
        primary: rgb(0x89, 0xB4, 0xFA),
        primary_hi: rgb(0x9C, 0xC0, 0xFC),
        primary_text: rgb(0x1E, 0x1E, 0x2E),
        primary_soft: rgba(0x89, 0xB4, 0xFA, 0.14),
        accent_text: rgb(0x89, 0xB4, 0xFA),
        success: rgb(0xA6, 0xE3, 0xA1),
        success_text: rgb(0xA6, 0xE3, 0xA1),
        success_soft: rgba(0xA6, 0xE3, 0xA1, 0.12),
        warning: rgb(0xF9, 0xE2, 0xAF),
        warning_text: rgb(0xF9, 0xE2, 0xAF),
        warning_soft: rgba(0xF9, 0xE2, 0xAF, 0.12),
        danger: rgb(0xF3, 0x8B, 0xA8),
        danger_text: rgb(0xF3, 0x8B, 0xA8),
        danger_soft: rgba(0xF3, 0x8B, 0xA8, 0.10),
        shadow: rgba(0x11, 0x11, 0x1B, 0.50),
        backdrop: rgba(0x11, 0x11, 0x1B, 0.72),
    }
}

pub fn colors(_theme: &Theme) -> Colors {
    current_theme_mode().palette()
}

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

pub const MONO: Font = Font::MONOSPACE;

pub fn mono_bold() -> Font {
    Font {
        weight: iced::font::Weight::Bold,
        ..Font::MONOSPACE
    }
}

// ---------------------------------------------------------------------------
// Application theme
// ---------------------------------------------------------------------------

pub fn app_theme() -> Theme {
    let mode = current_theme_mode();
    let c = mode.palette();
    Theme::custom(
        format!("PLFIN {}", mode.title()),
        Palette {
            background: c.bg,
            text: c.text,
            primary: c.primary,
            success: c.success,
            warning: c.warning,
            danger: c.danger,
        },
    )
}

// ---------------------------------------------------------------------------
// Radii / borders / shadows
// ---------------------------------------------------------------------------

pub fn solid_border(color: Color, width: f32) -> Border {
    Border {
        color,
        width,
        radius: 0.0.into(),
    }
}

pub fn soft_shadow(c: &Colors) -> Shadow {
    Shadow {
        color: c.shadow,
        offset: Vector::new(0.0, 2.0),
        blur_radius: 12.0,
    }
}

// ---------------------------------------------------------------------------
// Container styles
// ---------------------------------------------------------------------------

pub fn page(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.bg)),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn panel(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0),
        ..Default::default()
    }
}

pub fn card(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface_alt)),
        text_color: Some(c.text),
        border: solid_border(c.border, 1.0),
        ..Default::default()
    }
}

pub fn flat_card(theme: &Theme) -> container::Style {
    card(theme)
}

pub fn sidebar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        border: solid_border(c.sidebar_border, 1.0),
        ..Default::default()
    }
}

pub fn backdrop(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.backdrop)),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn accent_card(theme: &Theme, level: Badge) -> container::Style {
    let c = colors(theme);
    let accent = match level {
        Badge::Neutral => c.border,
        Badge::Primary => c.primary,
        Badge::Success => c.success,
        Badge::Warning => c.warning,
        Badge::Danger => c.danger,
    };
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        border: solid_border(accent, 1.0),
        shadow: soft_shadow(&c),
        ..Default::default()
    }
}

pub fn toolbar(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        ..Default::default()
    }
}

pub fn divider(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.border)),
        ..Default::default()
    }
}

pub fn divider_faint(theme: &Theme) -> container::Style {
    divider(theme)
}

pub fn rule(theme: &Theme) -> rule::Style {
    rule::Style {
        color: colors(theme).border,
        radius: 0.0.into(),
        fill_mode: rule::FillMode::Full,
        snap: true,
    }
}

pub fn sidebar_divider(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(fade(c.sidebar_text, 0.10))),
        ..Default::default()
    }
}

pub fn row_container(theme: &Theme, selected: bool) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(if selected {
            c.primary_soft
        } else {
            c.surface_alt
        })),
        text_color: Some(c.text),
        border: solid_border(if selected { c.primary } else { c.border }, 1.0),
        ..Default::default()
    }
}

pub fn table_head(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: None,
        text_color: Some(c.faint),
        border: Border::default(),
        ..Default::default()
    }
}

pub fn badge(theme: &Theme, level: Badge) -> container::Style {
    let c = colors(theme);
    let bg = match level {
        Badge::Neutral => c.surface_alt,
        Badge::Primary => c.primary_soft,
        Badge::Success => c.success_soft,
        Badge::Warning => c.warning_soft,
        Badge::Danger => c.danger_soft,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(badge_text(theme, level)),
        border: solid_border(Color::TRANSPARENT, 0.0),
        ..Default::default()
    }
}

pub fn badge_text(theme: &Theme, level: Badge) -> Color {
    let c = colors(theme);
    match level {
        Badge::Neutral => c.muted,
        Badge::Primary => c.accent_text,
        Badge::Success => c.success_text,
        Badge::Warning => c.warning_text,
        Badge::Danger => c.danger_text,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    Neutral,
    Primary,
    Success,
    Warning,
    Danger,
}

pub fn swatch(theme: &Theme, badge: Badge) -> container::Style {
    let c = colors(theme);
    let bg = match badge {
        Badge::Neutral => c.muted,
        Badge::Primary => c.primary,
        Badge::Success => c.success,
        Badge::Warning => c.warning,
        Badge::Danger => c.danger,
    };
    container::Style {
        background: Some(Background::Color(bg)),
        border: solid_border(Color::TRANSPARENT, 0.0),
        ..Default::default()
    }
}

pub fn tooltip(theme: &Theme) -> container::Style {
    let c = colors(theme);
    container::Style {
        background: Some(Background::Color(c.sidebar)),
        text_color: Some(c.sidebar_text),
        border: solid_border(c.sidebar_border, 1.0),
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// Button styles
// ---------------------------------------------------------------------------

fn button_base(c: &Colors) -> button::Style {
    button::Style {
        background: None,
        text_color: c.text,
        border: solid_border(Color::TRANSPARENT, 0.0),
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.background = Some(Background::Color(c.primary));
    style.border = solid_border(c.primary, 1.0);
    style.text_color = c.primary_text;
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.primary_hi));
            style.border = solid_border(c.primary_hi, 1.0);
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.primary)),
        button::Status::Disabled => {
            style.background = Some(Background::Color(c.surface_alt));
            style.border = solid_border(c.border, 1.0);
            style.text_color = c.faint;
        }
        button::Status::Active => {}
    }
    style
}

pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.muted;
    style.border = solid_border(c.border, 1.0);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
            style.border = solid_border(c.border_hi, 1.0);
        }
        button::Status::Pressed => {
            style.background = Some(Background::Color(c.input_bg));
            style.text_color = c.primary;
        }
        button::Status::Disabled => style.text_color = c.faint,
        button::Status::Active => {}
    }
    style
}

pub fn soft_button(theme: &Theme, status: button::Status) -> button::Style {
    ghost_button(theme, status)
}

pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.danger_text;
    style.background = Some(Background::Color(c.input_bg));
    style.border = solid_border(c.danger, 1.0);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.danger));
            style.text_color = c.primary_text;
        }
        button::Status::Pressed => style.background = Some(Background::Color(c.surface_alt)),
        button::Status::Disabled => {
            style.text_color = c.faint;
            style.border = solid_border(c.border, 1.0);
        }
        button::Status::Active => {}
    }
    style
}

pub fn danger_soft_button(theme: &Theme, status: button::Status) -> button::Style {
    danger_button(theme, status)
}

pub fn nav_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    if selected {
        style.text_color = c.sidebar_accent;
        style.background = Some(Background::Color(c.sidebar_active));
        style.border = solid_border(c.sidebar_accent, 1.0);
    } else {
        style.text_color = c.sidebar_muted;
        style.border = solid_border(c.sidebar_border, 1.0);
        match status {
            button::Status::Hovered => {
                style.background = Some(Background::Color(c.sidebar_active));
                style.text_color = c.sidebar_text;
                style.border = solid_border(c.sidebar_muted, 1.0);
            }
            button::Status::Pressed => {
                style.background = Some(Background::Color(c.sidebar));
                style.text_color = c.sidebar_accent;
            }
            button::Status::Disabled => style.text_color = fade(c.sidebar_muted, 0.5),
            button::Status::Active => {}
        }
    }
    style
}

pub fn sidebar_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.sidebar_muted;
    style.border = solid_border(c.sidebar_border, 1.0);
    match status {
        button::Status::Hovered => {
            style.background = Some(Background::Color(c.sidebar_active));
            style.text_color = c.sidebar_text;
            style.border = solid_border(c.sidebar_muted, 1.0);
        }
        button::Status::Pressed => {
            style.background = Some(Background::Color(c.sidebar));
            style.text_color = c.sidebar_accent;
        }
        button::Status::Disabled => style.text_color = fade(c.sidebar_muted, 0.5),
        button::Status::Active => {}
    }
    style
}

pub fn sidebar_segment_button(
    theme: &Theme,
    status: button::Status,
    selected: bool,
) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    if selected {
        style.background = Some(Background::Color(c.sidebar_active));
        style.text_color = c.sidebar_accent;
        style.border = solid_border(c.sidebar_accent, 1.0);
    } else {
        style.text_color = c.sidebar_muted;
        style.border = solid_border(c.sidebar_border, 1.0);
    }
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.sidebar_active));
            style.text_color = c.sidebar_text;
            style.border = solid_border(c.sidebar_muted, 1.0);
        }
    }
    style
}

pub fn row_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.text_color = c.text;
    style.background = Some(Background::Color(if selected {
        c.primary_soft
    } else {
        c.surface_alt
    }));
    style.border = solid_border(if selected { c.primary } else { c.border }, 1.0);
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.surface));
            style.border = solid_border(c.border_hi, 1.0);
        }
    }
    style
}

pub fn segment_button(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let c = colors(theme);
    let mut style = button_base(&c);
    style.border = solid_border(c.border, 1.0);
    if selected {
        style.background = Some(Background::Color(c.primary));
        style.text_color = c.primary_text;
        style.border = solid_border(c.primary, 1.0);
    } else {
        style.background = Some(Background::Color(c.surface));
        style.text_color = c.muted;
    }
    if let button::Status::Hovered = status {
        if !selected {
            style.background = Some(Background::Color(c.surface_alt));
            style.text_color = c.text;
            style.border = solid_border(c.border_hi, 1.0);
        }
    }
    style
}

// ---------------------------------------------------------------------------
// Input styles
// ---------------------------------------------------------------------------

pub fn text_input(theme: &Theme, status: ti::Status) -> ti::Style {
    let c = colors(theme);
    let (border_color, width) = match status {
        ti::Status::Focused { .. } => (c.primary, 1.5),
        ti::Status::Hovered => (c.border, 1.0),
        ti::Status::Disabled => (c.border, 1.0),
        ti::Status::Active => (c.border, 1.0),
    };
    ti::Style {
        background: Background::Color(c.input_bg),
        border: solid_border(border_color, width),
        icon: c.muted,
        placeholder: c.faint,
        value: c.text,
        selection: fade(c.primary, 0.25),
    }
}

pub fn pick_list(theme: &Theme, status: pl::Status) -> pl::Style {
    let c = colors(theme);
    let border_color = match status {
        pl::Status::Hovered | pl::Status::Opened { .. } => c.primary,
        pl::Status::Active => c.border,
    };
    pl::Style {
        text_color: c.text,
        placeholder_color: c.faint,
        handle_color: c.muted,
        background: Background::Color(c.input_bg),
        border: solid_border(border_color, 1.0),
    }
}

pub fn pick_menu(theme: &Theme) -> iced::overlay::menu::Style {
    let c = colors(theme);
    iced::overlay::menu::Style {
        background: Background::Color(c.surface),
        border: solid_border(c.border, 1.0),
        text_color: c.text,
        selected_text_color: c.primary_text,
        selected_background: Background::Color(c.primary),
        shadow: Shadow {
            color: c.shadow,
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
    }
}

pub fn scrollable(theme: &Theme, _status: sl::Status) -> sl::Style {
    let c = colors(theme);
    let rail = sl::Rail {
        background: Some(Background::Color(c.surface)),
        border: solid_border(Color::TRANSPARENT, 0.0),
        scroller: sl::Scroller {
            background: Background::Color(c.border_hi),
            border: solid_border(Color::TRANSPARENT, 0.0),
        },
    };
    sl::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: sl::AutoScroll {
            background: Background::Color(c.surface),
            border: solid_border(c.border, 1.0),
            shadow: Shadow::default(),
            icon: c.muted,
        },
    }
}

pub fn checkbox_style(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let c = colors(theme);
    let (checked, enabled) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, true),
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
        checkbox::Status::Disabled { is_checked } => (is_checked, false),
    };
    let (background, border) = if checked {
        (c.primary, c.primary)
    } else if enabled {
        (c.input_bg, c.border)
    } else {
        (c.surface_alt, c.border)
    };
    checkbox::Style {
        background: Background::Color(background),
        icon_color: c.primary_text,
        border: solid_border(border, 1.0),
        text_color: Some(if enabled { c.muted } else { c.faint }),
    }
}

pub fn toggler_style(theme: &Theme, status: toggler::Status) -> toggler::Style {
    let c = colors(theme);
    let (background, border, foreground) = match status {
        toggler::Status::Active { is_toggled: true } => (c.primary, c.primary, c.primary_text),
        toggler::Status::Hovered { is_toggled: true } => {
            (c.primary_hi, c.primary_hi, c.primary_text)
        }
        toggler::Status::Active { is_toggled: false } => (c.input_bg, c.border_hi, c.faint),
        toggler::Status::Hovered { is_toggled: false } => (c.surface_alt, c.border_hi, c.muted),
        toggler::Status::Disabled { is_toggled: false } => {
            (c.surface_alt, c.border, fade(c.faint, 0.5))
        }
        toggler::Status::Disabled { is_toggled: true } => (c.border, c.border, fade(c.muted, 0.5)),
    };
    toggler::Style {
        background: Background::Color(background),
        background_border_width: 1.0,
        background_border_color: border,
        foreground: Background::Color(foreground),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: Some(c.text),
        border_radius: Some(0.0.into()),
        padding_ratio: 0.1,
    }
}

pub fn slider_style(theme: &Theme, _status: slider::Status) -> slider::Style {
    let c = colors(theme);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(c.primary),
                Background::Color(c.surface_alt),
            ),
            width: 4.0,
            border: solid_border(Color::TRANSPARENT, 0.0),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                width: 12,
                border_radius: 0.0.into(),
            },
            background: Background::Color(c.primary),
            border_width: 0.0,
            border_color: c.primary,
        },
    }
}

// ---------------------------------------------------------------------------
// Text styles
// ---------------------------------------------------------------------------

fn tstyle(color: Color) -> text::Style {
    text::Style { color: Some(color) }
}

pub fn text_primary(theme: &Theme) -> text::Style {
    tstyle(colors(theme).text)
}

pub fn text_muted(theme: &Theme) -> text::Style {
    tstyle(colors(theme).muted)
}

pub fn text_faint(theme: &Theme) -> text::Style {
    tstyle(colors(theme).faint)
}

pub fn text_accent(theme: &Theme) -> text::Style {
    tstyle(colors(theme).accent_text)
}

pub fn text_success(theme: &Theme) -> text::Style {
    tstyle(colors(theme).success_text)
}

pub fn text_danger(theme: &Theme) -> text::Style {
    tstyle(colors(theme).danger_text)
}

pub fn text_warning(theme: &Theme) -> text::Style {
    tstyle(colors(theme).warning_text)
}

pub fn text_sidebar(theme: &Theme) -> text::Style {
    tstyle(colors(theme).sidebar_text)
}

pub fn text_sidebar_muted(theme: &Theme) -> text::Style {
    tstyle(colors(theme).sidebar_muted)
}

pub fn text_brand(theme: &Theme) -> text::Style {
    tstyle(colors(theme).sidebar_accent)
}

pub fn text_on_accent(theme: &Theme) -> text::Style {
    tstyle(colors(theme).primary_text)
}

pub fn text_badge(theme: &Theme, level: Badge) -> text::Style {
    tstyle(badge_text(theme, level))
}

// ---------------------------------------------------------------------------
// Color helpers
// ---------------------------------------------------------------------------

fn fade(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

pub fn status_badge(status: crate::models::InvoiceStatus) -> Badge {
    use crate::models::InvoiceStatus::*;
    match status {
        Draft => Badge::Neutral,
        Sent => Badge::Primary,
        Paid => Badge::Success,
        Overdue => Badge::Danger,
        Void => Badge::Neutral,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_prefs_template_is_valid_toml() {
        let _: toml::Table = toml::from_str(DEFAULT_PREFS_TOML).unwrap();
        let prefs = parse_preferences(DEFAULT_PREFS_TOML).unwrap();
        assert_eq!(prefs, Preferences::default());
        assert_eq!(prefs.theme, ThemeMode::Paper);
        assert_eq!(prefs.zoom, 100);
    }

    #[test]
    fn parses_theme_mode_and_clamps_zoom() {
        let prefs = parse_preferences("theme = \"INK\"\nzoom = 500\n").unwrap();
        assert_eq!(prefs.theme, ThemeMode::Ink);
        assert_eq!(prefs.zoom, 300);

        let prefs = parse_preferences("theme = \"paper\"\nzoom = 20\n").unwrap();
        assert_eq!(prefs.theme, ThemeMode::Paper);
        assert_eq!(prefs.zoom, 80);

        let prefs = parse_preferences("zoom = -10\n").unwrap();
        assert_eq!(prefs.zoom, 80);

        let prefs = parse_preferences("theme = \"unknown\"\nzoom = 140\n").unwrap();
        assert_eq!(prefs.theme, ThemeMode::Paper);
        assert_eq!(prefs.zoom, 140);
    }

    #[test]
    fn loads_themes_and_ignores_legacy_color_sections() {
        let prefs = parse_preferences(
            "theme = \"ink\"\nzoom = 150\n[colors]\nprimary = \"#FF0000\"\n[palette]\nbg = \"#000000\"\n",
        )
        .unwrap();
        assert_eq!(
            prefs,
            Preferences {
                theme: ThemeMode::Ink,
                zoom: 150,
            }
        );
    }

    #[test]
    fn saves_clean_preferences_without_legacy_color_sections() {
        let dir = std::env::temp_dir().join(format!("plfin-prefs-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("prefs.toml");
        let prefs = Preferences {
            theme: ThemeMode::Ink,
            zoom: 150,
        };

        save_preferences(prefs, &path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("[colors]"));
        assert!(!text.contains("[palette]"));
        assert_eq!(load_preferences(&path).unwrap(), prefs);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creates_default_preferences_when_missing() {
        let dir = std::env::temp_dir().join(format!("plfin-prefs-missing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("prefs.toml");

        assert_eq!(load_preferences(&path).unwrap(), Preferences::default());
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
