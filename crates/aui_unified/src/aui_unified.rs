//! Direct deduplicated unification of real upstream Rust UI/GPU/Layout/A11y/ZeroCopy engines.
//! Zero adapter boilerplate, zero wrapper layers — every symbol IS the real upstream crate,
//! compiled once from one deduplicated workspace `Cargo.lock`.

#![forbid(unsafe_code)]

pub use accesskit;
pub use aui_core;
pub use aui_craft;
pub use aui_design;
pub use aui_ui;
pub use aui_wgsl;
pub use gpui_macros;
pub use gpui_shared_string;
pub use naga;
pub use taffy;
pub use zerocopy;

#[cfg(feature = "bevy")]
pub use bevy_app;
#[cfg(feature = "bevy")]
pub use bevy_ecs;
#[cfg(feature = "dioxus")]
pub use dioxus;
#[cfg(feature = "egui")]
pub use egui;
#[cfg(feature = "gpui")]
pub use gpui;
#[cfg(feature = "gpui")]
pub use gpui_component;
#[cfg(feature = "iced")]
pub use iced_core;
#[cfg(feature = "wgpu")]
pub use wgpu;
#[cfg(feature = "winit")]
pub use winit;

/// List real upstream engines unified into this build.
#[must_use]
pub fn unified_engines() -> Vec<&'static str> {
    let mut out = vec!["zerocopy", "taffy", "accesskit", "naga"];
    if cfg!(feature = "wgpu") {
        out.push("wgpu");
    }
    if cfg!(feature = "winit") {
        out.push("winit");
    }
    if cfg!(feature = "egui") {
        out.push("egui");
    }
    if cfg!(feature = "iced") {
        out.push("iced_core");
    }
    if cfg!(feature = "bevy") {
        out.push("bevy_ecs");
    }
    if cfg!(feature = "gpui") {
        out.push("gpui");
    }
    if cfg!(feature = "dioxus") {
        out.push("dioxus");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_upstream_engines_unify_directly_with_zero_wrappers() {
        let engines = unified_engines();
        assert!(engines.contains(&"naga"));
        assert!(engines.contains(&"taffy"));
        assert!(engines.contains(&"wgpu"));
        assert!(engines.contains(&"winit"));
        assert!(engines.contains(&"egui"));
        assert!(engines.contains(&"iced_core"));
        assert!(engines.contains(&"bevy_ecs"));

        // Direct use of real upstream types with zero wrapper layers
        #[cfg(feature = "wgpu")]
        let _usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        #[cfg(feature = "egui")]
        let _v = egui::Visuals::dark();
        #[cfg(feature = "iced")]
        let _c = iced_core::Color::WHITE;
        #[cfg(feature = "bevy")]
        let mut _world = bevy_ecs::world::World::new();
    }
}
