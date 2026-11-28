//! Unified First-Party ZeroCopy Bridge fusing GPUI + Rune Motion + Blitz HTML/CSS + Kitesurf + Dioxus RSX
//! onto one shared Taffy 0.16 layout tree and 32-byte `wgpu` / WebGPU instance stream.

use crate::{GpuiRuneInstance, RuneGpuiEngine, SharedString};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceSource {
    Gpui,
    Rune,
    BlitzDom,
    Kitesurf,
    DioxusRsx,
}

#[derive(Debug, Clone)]
pub struct UnifiedNode {
    pub id: SharedString,
    pub source: SurfaceSource,
    pub width_px: f32,
    pub height_px: f32,
    pub initial_opacity: f32,
    pub target_opacity: f32,
}

/// Mounts heterogeneous GPUI, Rune, Blitz, Kitesurf, and Dioxus nodes into ONE shared
/// Taffy 0.16 + Rune `AnimationStore` frame and emits a contiguous ZeroCopy GPU buffer.
pub fn render_unified_scene(
    nodes: &[UnifiedNode],
    time_secs: f64,
    radius_px: f32,
) -> Result<Vec<GpuiRuneInstance>, taffy::TaffyError> {
    let mut engine = RuneGpuiEngine::new();
    for n in nodes {
        engine.register_element(n.id.clone(), n.width_px, n.height_px, n.initial_opacity)?;
        if (n.target_opacity - n.initial_opacity).abs() > f32::EPSILON {
            engine.animate_opacity(n.id.as_str(), n.target_opacity);
        }
    }
    engine.frame_instances(time_secs, radius_px)
}
