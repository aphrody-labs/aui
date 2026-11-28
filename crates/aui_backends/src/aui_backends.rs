//! Deduplicated feature-gated native UI & GPU adapters (`#![forbid(unsafe_code)]`).
//!
//! Shares ONE workspace `wgpu 30.0.2`, `naga 30.0.2`, `taffy 0.16.0`, `accesskit 0.25.2`,
//! and `zerocopy 0.8.66` across GPUI, egui, Iced/libcosmic, Dioxus, Bevy, and winit.

#![forbid(unsafe_code)]

use aui_core::{AuiColor, AuiRect, AuiTheme};

#[cfg(feature = "egui-backend")]
pub mod egui_adapter {
    use super::{AuiColor, AuiRect, AuiTheme};

    #[must_use]
    pub fn to_egui_color(c: AuiColor) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
    }

    #[must_use]
    pub fn to_egui_rect(r: AuiRect) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(r.x, r.y), egui::vec2(r.width, r.height))
    }

    #[must_use]
    pub fn to_egui_visuals(theme: AuiTheme) -> egui::Visuals {
        let mut v = if theme.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.panel_fill = to_egui_color(theme.surface);
        v.window_fill = to_egui_color(theme.elevated);
        v.override_text_color = Some(to_egui_color(theme.foreground));
        v
    }
}

#[cfg(feature = "iced-backend")]
pub mod iced_adapter {
    use super::{AuiColor, AuiRect};

    #[must_use]
    pub fn to_iced_color(c: AuiColor) -> iced_core::Color {
        iced_core::Color::from_rgba8(c.r, c.g, c.b, f32::from(c.a) / 255.0)
    }

    #[must_use]
    pub fn to_iced_rect(r: AuiRect) -> iced_core::Rectangle {
        iced_core::Rectangle {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        }
    }
}

#[cfg(feature = "bevy-backend")]
pub mod bevy_adapter {
    use super::{AuiPreset, AuiTheme};
    use bevy_app::{App, Plugin};
    use bevy_ecs::prelude::{Component, Resource};

    #[derive(Debug, Clone, Copy, Resource)]
    pub struct AuiThemeResource(pub AuiTheme);

    #[derive(Debug, Clone, Component)]
    pub struct AuiSceneBufferComponent(pub Vec<u8>);

    #[derive(Debug, Clone, Copy)]
    pub struct AuiBevyPlugin(pub AuiPreset);

    impl Plugin for AuiBevyPlugin {
        fn build(&self, app: &mut App) {
            app.insert_resource(resource_from_preset(self.0));
        }
    }

    #[must_use]
    pub fn resource_from_preset(preset: AuiPreset) -> AuiThemeResource {
        AuiThemeResource(AuiTheme::resolve(preset))
    }
}

#[cfg(feature = "bevy-backend")]
use aui_core::AuiPreset;

#[cfg(feature = "gpui-backend")]
pub mod gpui_adapter {
    use super::AuiColor;

    #[must_use]
    pub fn to_gpui_rgba(c: AuiColor) -> gpui::Rgba {
        gpui::Rgba {
            r: f32::from(c.r) / 255.0,
            g: f32::from(c.g) / 255.0,
            b: f32::from(c.b) / 255.0,
            a: f32::from(c.a) / 255.0,
        }
    }
}

/// Summary of enabled native adapters compiled into this binary.
#[must_use]
pub fn enabled_backends() -> Vec<&'static str> {
    let mut out = Vec::new();
    if cfg!(feature = "gpui-backend") {
        out.push("gpui");
    }
    if cfg!(feature = "egui-backend") {
        out.push("egui");
    }
    if cfg!(feature = "iced-backend") {
        out.push("iced");
    }
    if cfg!(feature = "dioxus-backend") {
        out.push("dioxus");
    }
    if cfg!(feature = "bevy-backend") {
        out.push("bevy");
    }
    if cfg!(feature = "wgpu-backend") {
        out.push("wgpu");
    }
    if cfg!(feature = "winit-backend") {
        out.push("winit");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_deduplicated_backends_convert_zerocopy_tokens_cleanly() {
        let theme = AuiTheme::resolve(AuiPreset::AstryxDark);
        let rect = AuiRect {
            x: 10.0,
            y: 20.0,
            width: 240.0,
            height: 48.0,
        };
        #[cfg(feature = "egui-backend")]
        {
            let v = egui_adapter::to_egui_visuals(theme);
            assert_eq!(v.panel_fill, egui_adapter::to_egui_color(theme.surface));
            assert_eq!(egui_adapter::to_egui_rect(rect).width(), 240.0);
        }
        #[cfg(feature = "iced-backend")]
        {
            let ic = iced_adapter::to_iced_color(theme.accent);
            assert!(ic.a > 0.99);
            assert_eq!(iced_adapter::to_iced_rect(rect).height, 48.0);
        }
        #[cfg(feature = "bevy-backend")]
        {
            let res = bevy_adapter::resource_from_preset(AuiPreset::KumoDark);
            assert!(res.0.passes_wcag_aa());
        }
        assert!(!enabled_backends().is_empty());
    }
}
