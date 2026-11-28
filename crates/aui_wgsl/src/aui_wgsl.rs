//! Real `naga 30.0.2` WGSL frontend, full validator, binding/entrypoint reflector, and emitter.
//! Zero regex hacks. Zero WebGL/GLSL fallback.

#![forbid(unsafe_code)]

use aui_core::{AuiPreset, AuiTheme, wyhash64};
use naga::ShaderStage;
use naga::back::wgsl as naga_wgsl_back;
use naga::front::wgsl as naga_wgsl_front;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WgslStage {
    Vertex,
    Fragment,
    Compute,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WgslEntryPoint {
    pub stage: WgslStage,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WgslBinding {
    pub group: u32,
    pub binding: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WgslReflection {
    pub entry_points: Vec<WgslEntryPoint>,
    pub bindings: Vec<WgslBinding>,
    pub fingerprint: u64,
    pub normalized_wgsl: String,
}

#[derive(Debug, Error)]
pub enum WgslNagaError {
    #[error("WGSL source is empty")]
    Empty,
    #[error("naga WGSL parse error: {0}")]
    Parse(String),
    #[error("naga WGSL validation error: {0}")]
    Validate(String),
    #[error("WGSL module has zero shader entrypoints")]
    NoEntryPoints,
    #[error("naga WGSL emit error: {0}")]
    Emit(String),
}

/// Parse, validate (`ValidationFlags::all()`), reflect, and emit canonical WGSL via real `naga 30.0.2`.
pub fn validate_and_reflect_wgsl(source: &str) -> Result<WgslReflection, WgslNagaError> {
    if source.trim().is_empty() {
        return Err(WgslNagaError::Empty);
    }
    let module = naga_wgsl_front::parse_str(source)
        .map_err(|err| WgslNagaError::Parse(err.emit_to_string(source)))?;

    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::all());
    let info = validator
        .validate(&module)
        .map_err(|err| WgslNagaError::Validate(err.emit_to_string(source)))?;

    let mut entry_points = Vec::with_capacity(module.entry_points.len());
    for ep in &module.entry_points {
        let stage = match ep.stage {
            ShaderStage::Vertex => WgslStage::Vertex,
            ShaderStage::Fragment => WgslStage::Fragment,
            _ => WgslStage::Compute,
        };
        entry_points.push(WgslEntryPoint {
            stage,
            name: ep.name.clone(),
        });
    }
    if entry_points.is_empty() {
        return Err(WgslNagaError::NoEntryPoints);
    }

    let mut bindings = Vec::new();
    for (_, gv) in module.global_variables.iter() {
        if let Some(ref rb) = gv.binding {
            bindings.push(WgslBinding {
                group: rb.group,
                binding: rb.binding,
            });
        }
    }
    bindings.sort_by_key(|b| (b.group, b.binding));

    let normalized_wgsl =
        naga_wgsl_back::write_string(&module, &info, naga_wgsl_back::WriterFlags::empty())
            .map_err(|err| WgslNagaError::Emit(err.to_string()))?;

    let mut fingerprint = wyhash64(normalized_wgsl.as_bytes(), 0x4E41_4741);
    if fingerprint == 0 {
        fingerprint = 1;
    }

    Ok(WgslReflection {
        entry_points,
        bindings,
        fingerprint,
        normalized_wgsl,
    })
}

/// Emit a real Naga-validated WebGPU WGSL surface shader bound to the 160-byte `AuiThemeUniforms`.
#[must_use]
pub fn default_theme_surface_wgsl(preset: AuiPreset) -> String {
    let theme = AuiTheme::resolve(preset);
    let mix_factor = if theme.is_dark { "0.35" } else { "0.15" };
    format!(
        r#"struct AuiThemeUniforms {{
    canvas: vec4<f32>,
    surface: vec4<f32>,
    elevated: vec4<f32>,
    border: vec4<f32>,
    foreground: vec4<f32>,
    muted: vec4<f32>,
    accent: vec4<f32>,
    danger: vec4<f32>,
    warning: vec4<f32>,
    success: vec4<f32>,
}}

@group(0) @binding(0) var<uniform> theme: AuiThemeUniforms;

struct VsOut {{
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}}

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {{
    var verts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -3.0),
        vec2<f32>(3.0, 1.0),
        vec2<f32>(-1.0, 1.0),
    );
    let p = verts[vid];
    var out: VsOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = p * 0.5 + vec2<f32>(0.5, 0.5);
    return out;
}}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {{
    let base = mix(theme.canvas, theme.surface, {mix_factor});
    let glow = smoothstep(0.75, 1.0, in.uv.y) * 0.08;
    return vec4<f32>(mix(base.rgb, theme.accent.rgb, glow), 1.0);
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_naga_validates_reflects_and_rejects_broken_or_glsl_shaders() {
        let src = default_theme_surface_wgsl(AuiPreset::AstryxDark);
        let refl = validate_and_reflect_wgsl(&src).expect("naga valid");
        assert_eq!(refl.entry_points.len(), 2);
        assert_eq!(
            refl.bindings,
            vec![WgslBinding {
                group: 0,
                binding: 0
            }]
        );
        assert_ne!(refl.fingerprint, 0);

        // Real Naga catches type errors AND legacy GLSL
        assert!(validate_and_reflect_wgsl("void main() { gl_FragColor = vec4(1.0); }").is_err());
        assert!(
            validate_and_reflect_wgsl(
                "@fragment fn fs() -> @location(0) vec4<f32> { return 123u; }"
            )
            .is_err()
        );
    }
}
