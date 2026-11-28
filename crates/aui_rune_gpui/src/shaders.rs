//! 19 verbatim WGSL GPU shaders disassembled from `anomalyco/rune` (`dev`):
//! - 12 `rune-fx` shaders (blur, common, distort, electric, extras, fill, fire, firesim, glow, mip, motion, pulse)
//! - 7 `rune-light` shaders (common, composite, field, gbuffer, gi radiance cascades, glass, SDF shadow)

pub const FX_COMMON_WGSL: &str = include_str!("../shaders/fx/common.wgsl");
pub const FX_BLUR_WGSL: &str = include_str!("../shaders/fx/blur.wgsl");
pub const FX_DISTORT_WGSL: &str = include_str!("../shaders/fx/distort.wgsl");
pub const FX_ELECTRIC_WGSL: &str = include_str!("../shaders/fx/electric.wgsl");
pub const FX_EXTRAS_WGSL: &str = include_str!("../shaders/fx/extras.wgsl");
pub const FX_FILL_WGSL: &str = include_str!("../shaders/fx/fill.wgsl");
pub const FX_FIRE_WGSL: &str = include_str!("../shaders/fx/fire.wgsl");
pub const FX_FIRESIM_WGSL: &str = include_str!("../shaders/fx/firesim.wgsl");
pub const FX_GLOW_WGSL: &str = include_str!("../shaders/fx/glow.wgsl");
pub const FX_MIP_WGSL: &str = include_str!("../shaders/fx/mip.wgsl");
pub const FX_MOTION_WGSL: &str = include_str!("../shaders/fx/motion.wgsl");
pub const FX_PULSE_WGSL: &str = include_str!("../shaders/fx/pulse.wgsl");

pub const LIGHT_COMMON_WGSL: &str = include_str!("../shaders/light/common.wgsl");
pub const LIGHT_COMPOSITE_WGSL: &str = include_str!("../shaders/light/composite.wgsl");
pub const LIGHT_FIELD_WGSL: &str = include_str!("../shaders/light/field.wgsl");
pub const LIGHT_GBUFFER_WGSL: &str = include_str!("../shaders/light/gbuffer.wgsl");
pub const LIGHT_GI_WGSL: &str = include_str!("../shaders/light/gi.wgsl");
pub const LIGHT_GLASS_WGSL: &str = include_str!("../shaders/light/glass.wgsl");
pub const LIGHT_SHADOW_WGSL: &str = include_str!("../shaders/light/shadow.wgsl");

pub const ALL_SHADERS: &[(&str, &str)] = &[
    ("fx/common", FX_COMMON_WGSL),
    ("fx/blur", FX_BLUR_WGSL),
    ("fx/distort", FX_DISTORT_WGSL),
    ("fx/electric", FX_ELECTRIC_WGSL),
    ("fx/extras", FX_EXTRAS_WGSL),
    ("fx/fill", FX_FILL_WGSL),
    ("fx/fire", FX_FIRE_WGSL),
    ("fx/firesim", FX_FIRESIM_WGSL),
    ("fx/glow", FX_GLOW_WGSL),
    ("fx/mip", FX_MIP_WGSL),
    ("fx/motion", FX_MOTION_WGSL),
    ("fx/pulse", FX_PULSE_WGSL),
    ("light/common", LIGHT_COMMON_WGSL),
    ("light/composite", LIGHT_COMPOSITE_WGSL),
    ("light/field", LIGHT_FIELD_WGSL),
    ("light/gbuffer", LIGHT_GBUFFER_WGSL),
    ("light/gi", LIGHT_GI_WGSL),
    ("light/glass", LIGHT_GLASS_WGSL),
    ("light/shadow", LIGHT_SHADOW_WGSL),
];

/// Composes `common.wgsl` + a Rune FX/Light shader and validates the combined WGSL with Naga 30.
pub fn validate_composed_shader(common: &str, shader: &str) -> Result<usize, String> {
    let combined = format!("{common}\n{shader}");
    let module = naga::front::wgsl::parse_str(&combined).map_err(|e| e.emit_to_string(&combined))?;
    Ok(module.entry_points.len())
}
