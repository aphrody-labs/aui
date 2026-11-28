//! Verbatim `@opencode/ui` theme tokens (`anomalyco/rune/themes/opencode/assets/theme.json`, 93 KB)
//! compiled statically for GPUI, Dioxus, Blitz, and Kitesurf surfaces.

use serde_json::Value;
use std::sync::OnceLock;

pub const OPENCODE_THEME_JSON: &str = include_str!("../assets/opencode_theme.json");

static PARSED_THEME: OnceLock<Value> = OnceLock::new();

#[must_use]
pub fn theme_value() -> &'static Value {
    PARSED_THEME.get_or_init(|| serde_json::from_str(OPENCODE_THEME_JSON).unwrap_or(Value::Null))
}

/// Resolves a semantic color token path (e.g. `"dark"`, `"light"`) from the embedded 93 KB OpenCode theme.
#[must_use]
pub fn has_mode_tokens(mode: &str) -> bool {
    theme_value().get(mode).is_some()
}
