//! Small persistence helpers for UI preferences in `prefs.toml`.

use crate::ui::theme::{self, Preferences};

/// Load persisted UI preferences. Missing files are created with defaults.
pub fn load_preferences() -> Preferences {
    let prefs = theme::load_preferences(theme::prefs_path()).unwrap_or_default();
    theme::apply_preferences(prefs);
    prefs
}

/// Persist UI preferences and apply them immediately.
pub fn save_preferences(prefs: Preferences) {
    let prefs = Preferences {
        zoom: prefs.zoom.clamp(80, 300),
        ..prefs
    };
    theme::apply_preferences(prefs);
    let _ = theme::save_preferences(prefs, theme::prefs_path());
}
