//! Zero-copy UI kernel (`#![forbid(unsafe_code)]`, `google/zerocopy 0.8`, `taffy 0.16`, `accesskit 0.25`).
//!
//! Single shared binary & semantic foundation consumed by GPUI, egui, Iced/libcosmic,
//! Dioxus, Bevy, WebGPU WGSL, Wasm, and Bun FFI.

#![forbid(unsafe_code)]

use accesskit::{
    Node as AkNode, NodeId as AkNodeId, Role as AkRole, TreeInfo as AkTree, TreeUpdate,
};
use serde::{Deserialize, Serialize};
use taffy::prelude::{
    AvailableSpace, Dimension, Display, FlexDirection, Layout, LengthPercentage,
    LengthPercentageAuto, Rect as TaffyRect, Size as TaffySize, Style, TaffyTree,
};
use thiserror::Error;
use zerocopy::little_endian::{I16 as I16Le, I32 as I32Le, U16 as U16Le, U32 as U32Le};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

pub const AUI_SCENE_MAGIC: [u8; 4] = *b"AUI1";
pub const AUI_SCENE_VERSION: u16 = 1;
pub const AUI_MAX_SCENE_NODES: u32 = 65_536;
pub const AUI_ROOT_PARENT: u32 = u32::MAX;

pub const AUI_FLAG_VISIBLE: u8 = 1 << 0;
pub const AUI_FLAG_INTERACTIVE: u8 = 1 << 1;
pub const AUI_FLAG_FOCUSED: u8 = 1 << 2;
pub const AUI_FLAG_CLIP: u8 = 1 << 3;

/// Deterministic 64-bit Wyhash (`oven-sh/bun` compatible mixing constants).
#[inline]
#[must_use]
pub fn wyhash64(data: &[u8], seed: u64) -> u64 {
    const P0: u64 = 0xa076_1d64_78bd_642f;
    const P1: u64 = 0xe703_7ed1_a0b4_28db;
    const P2: u64 = 0x8ebc_6af0_9c88_c6e3;
    const P3: u64 = 0x5899_65cc_7537_4cc3;

    #[inline]
    fn mum(a: u64, b: u64) -> u64 {
        let r = u128::from(a).wrapping_mul(u128::from(b));
        (r as u64) ^ ((r >> 64) as u64)
    }

    let mut s = seed ^ P0;
    let (chunks, rem) = data.as_chunks::<8>();
    for chunk in chunks {
        s = mum(s ^ u64::from_le_bytes(*chunk), P1);
    }
    if !rem.is_empty() {
        let mut tail = [0u8; 8];
        tail[..rem.len()].copy_from_slice(rem);
        s = mum(s ^ u64::from_le_bytes(tail), P2);
    }
    mum(s ^ (data.len() as u64), P3)
}

/// Zero-copy 4-byte sRGBA8 color with perceptual OKLCH interpolation and WCAG 2.2 AA contrast.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Default,
    Serialize,
    Deserialize,
    FromBytes,
    IntoBytes,
    Immutable,
    KnownLayout,
    Unaligned,
)]
#[repr(C)]
pub struct AuiColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

const _: () = assert!(size_of::<AuiColor>() == 4 && align_of::<AuiColor>() == 1);

impl AuiColor {
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    #[must_use]
    pub const fn from_hex24(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xff) as u8,
            g: ((hex >> 8) & 0xff) as u8,
            b: (hex & 0xff) as u8,
            a: 0xff,
        }
    }

    #[must_use]
    pub const fn to_hex24(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    #[must_use]
    pub const fn to_rgba32(self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | (self.a as u32)
    }

    #[must_use]
    pub fn to_css_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    #[must_use]
    pub fn to_f32_rgba(self) -> [f32; 4] {
        [
            f32::from(self.r) / 255.0,
            f32::from(self.g) / 255.0,
            f32::from(self.b) / 255.0,
            f32::from(self.a) / 255.0,
        ]
    }

    #[must_use]
    pub fn relative_luminance(self) -> f64 {
        fn lin(c: u8) -> f64 {
            let s = f64::from(c) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG 2.2 contrast ratio in `[1.0, 21.0]`.
    #[must_use]
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Perceptually uniform linear-sRGB/OKLab blend.
    #[must_use]
    pub fn lerp_oklab(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let a = self.to_oklab();
        let b = other.to_oklab();
        Self::from_oklab([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ])
    }

    fn to_oklab(self) -> [f64; 3] {
        fn to_lin(c: u8) -> f64 {
            let s = f64::from(c) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        let (r, g, b) = (to_lin(self.r), to_lin(self.g), to_lin(self.b));
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        [
            0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
        ]
    }

    fn from_oklab(lab: [f64; 3]) -> Self {
        fn to_srgb(v: f64) -> u8 {
            let clamped = v.clamp(0.0, 1.0);
            let s = if clamped <= 0.0031308 {
                12.92 * clamped
            } else {
                1.055 * clamped.powf(1.0 / 2.4) - 0.055
            };
            (s.clamp(0.0, 1.0) * 255.0).round() as u8
        }
        let l_ = lab[0] + 0.3963377774 * lab[1] + 0.2158037573 * lab[2];
        let m_ = lab[0] - 0.1055613458 * lab[1] - 0.0638541728 * lab[2];
        let s_ = lab[0] - 0.0894841775 * lab[1] - 1.2914855480 * lab[2];
        let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
        let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
        let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
        let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
        Self::rgba(to_srgb(r), to_srgb(g), to_srgb(b), 255)
    }
}

/// Pluggable November-2026 design system presets (zero hardcoded lock-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AuiPreset {
    #[default]
    AstryxDark,
    KumoDark,
    ViceCitySunset,
    StudioLight,
    CosmicDark,
    ZedOneDark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuiTheme {
    pub preset: AuiPreset,
    pub is_dark: bool,
    pub canvas: AuiColor,
    pub surface: AuiColor,
    pub elevated: AuiColor,
    pub border: AuiColor,
    pub foreground: AuiColor,
    pub muted: AuiColor,
    pub accent: AuiColor,
    pub danger: AuiColor,
    pub warning: AuiColor,
    pub success: AuiColor,
}

/// 160-byte WebGPU / Wasm zero-copy uniform buffer (`10 x vec4<f32>`).
#[derive(Debug, Clone, Copy, PartialEq, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
pub struct AuiThemeUniforms {
    pub canvas: [f32; 4],
    pub surface: [f32; 4],
    pub elevated: [f32; 4],
    pub border: [f32; 4],
    pub foreground: [f32; 4],
    pub muted: [f32; 4],
    pub accent: [f32; 4],
    pub danger: [f32; 4],
    pub warning: [f32; 4],
    pub success: [f32; 4],
}

const _: () = assert!(size_of::<AuiThemeUniforms>() == 160 && align_of::<AuiThemeUniforms>() == 4);

impl AuiTheme {
    #[must_use]
    pub const fn resolve(preset: AuiPreset) -> Self {
        match preset {
            AuiPreset::AstryxDark => Self {
                preset,
                is_dark: true,
                canvas: AuiColor::from_hex24(0x0B0C10),
                surface: AuiColor::from_hex24(0x141720),
                elevated: AuiColor::from_hex24(0x1C2130),
                border: AuiColor::from_hex24(0x262B38),
                foreground: AuiColor::from_hex24(0xF5F7FA),
                muted: AuiColor::from_hex24(0xA0A8B8),
                accent: AuiColor::from_hex24(0x3B82F6),
                danger: AuiColor::from_hex24(0xEF4444),
                warning: AuiColor::from_hex24(0xF59E0B),
                success: AuiColor::from_hex24(0x22C55E),
            },
            AuiPreset::KumoDark => Self {
                preset,
                is_dark: true,
                canvas: AuiColor::from_hex24(0x0E0F12),
                surface: AuiColor::from_hex24(0x17191E),
                elevated: AuiColor::from_hex24(0x20232B),
                border: AuiColor::from_hex24(0x2B2F3A),
                foreground: AuiColor::from_hex24(0xF8FAFC),
                muted: AuiColor::from_hex24(0x9CA3AF),
                accent: AuiColor::from_hex24(0xF6821F),
                danger: AuiColor::from_hex24(0xF87171),
                warning: AuiColor::from_hex24(0xFBBF24),
                success: AuiColor::from_hex24(0x34D399),
            },
            AuiPreset::ViceCitySunset => Self {
                preset,
                is_dark: true,
                canvas: AuiColor::from_hex24(0x0D0B14),
                surface: AuiColor::from_hex24(0x181326),
                elevated: AuiColor::from_hex24(0x231B38),
                border: AuiColor::from_hex24(0x32264D),
                foreground: AuiColor::from_hex24(0xFAF8FC),
                muted: AuiColor::from_hex24(0xB8A9D1),
                accent: AuiColor::from_hex24(0xFF2E93),
                danger: AuiColor::from_hex24(0xFF4D6D),
                warning: AuiColor::from_hex24(0xFFB703),
                success: AuiColor::from_hex24(0x06D6A0),
            },
            AuiPreset::StudioLight => Self {
                preset,
                is_dark: false,
                canvas: AuiColor::from_hex24(0xF8FAFC),
                surface: AuiColor::from_hex24(0xFFFFFF),
                elevated: AuiColor::from_hex24(0xF1F5F9),
                border: AuiColor::from_hex24(0xCBD5E1),
                foreground: AuiColor::from_hex24(0x0F172A),
                muted: AuiColor::from_hex24(0x475569),
                accent: AuiColor::from_hex24(0x2563EB),
                danger: AuiColor::from_hex24(0xDC2626),
                warning: AuiColor::from_hex24(0xD97706),
                success: AuiColor::from_hex24(0x16A34A),
            },
            AuiPreset::CosmicDark => Self {
                preset,
                is_dark: true,
                canvas: AuiColor::from_hex24(0x111216),
                surface: AuiColor::from_hex24(0x1B1D24),
                elevated: AuiColor::from_hex24(0x242833),
                border: AuiColor::from_hex24(0x323746),
                foreground: AuiColor::from_hex24(0xF4F5F8),
                muted: AuiColor::from_hex24(0xA6ADBD),
                accent: AuiColor::from_hex24(0x94EBEB),
                danger: AuiColor::from_hex24(0xF16161),
                warning: AuiColor::from_hex24(0xF7E062),
                success: AuiColor::from_hex24(0x92CF9C),
            },
            AuiPreset::ZedOneDark => Self {
                preset,
                is_dark: true,
                canvas: AuiColor::from_hex24(0x282C34),
                surface: AuiColor::from_hex24(0x21252B),
                elevated: AuiColor::from_hex24(0x2F343E),
                border: AuiColor::from_hex24(0x3E4451),
                foreground: AuiColor::from_hex24(0xDCE0E5),
                muted: AuiColor::from_hex24(0xA9AFBC),
                accent: AuiColor::from_hex24(0x61AFEF),
                danger: AuiColor::from_hex24(0xE06C75),
                warning: AuiColor::from_hex24(0xE5C07B),
                success: AuiColor::from_hex24(0x98C379),
            },
        }
    }

    #[must_use]
    pub fn passes_wcag_aa(self) -> bool {
        self.foreground.contrast_ratio(self.canvas) >= 4.5
            && self.foreground.contrast_ratio(self.surface) >= 4.5
            && self.muted.contrast_ratio(self.surface) >= 4.5
    }

    #[must_use]
    pub fn to_uniforms(self) -> AuiThemeUniforms {
        AuiThemeUniforms {
            canvas: self.canvas.to_f32_rgba(),
            surface: self.surface.to_f32_rgba(),
            elevated: self.elevated.to_f32_rgba(),
            border: self.border.to_f32_rgba(),
            foreground: self.foreground.to_f32_rgba(),
            muted: self.muted.to_f32_rgba(),
            accent: self.accent.to_f32_rgba(),
            danger: self.danger.to_f32_rgba(),
            warning: self.warning.to_f32_rgba(),
            success: self.success.to_f32_rgba(),
        }
    }
}

/// Zero-copy 16-byte geometry rectangle.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Default,
    Serialize,
    Deserialize,
    FromBytes,
    IntoBytes,
    Immutable,
    KnownLayout,
)]
#[repr(C)]
pub struct AuiRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

const _: () = assert!(size_of::<AuiRect>() == 16 && align_of::<AuiRect>() == 4);

/// 24-byte zero-copy binary scene header.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, FromBytes, IntoBytes, Immutable, KnownLayout, Unaligned,
)]
#[repr(C)]
pub struct AuiSceneHeader {
    pub magic: [u8; 4],
    pub version: U16Le,
    pub flags: U16Le,
    pub node_count: U32Le,
    pub viewport_w: U32Le,
    pub viewport_h: U32Le,
    pub frame_seq: U32Le,
}

/// 40-byte zero-copy binary UI element record.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, FromBytes, IntoBytes, Immutable, KnownLayout, Unaligned,
)]
#[repr(C)]
pub struct AuiNodeRecord {
    pub node_id: U32Le,
    pub parent_id: U32Le,
    pub kind: u8,
    pub flags: u8,
    pub z_index: I16Le,
    pub x: I32Le,
    pub y: I32Le,
    pub w: U32Le,
    pub h: U32Le,
    pub bg_rgba: U32Le,
    pub fg_rgba: U32Le,
    pub radius_px: U16Le,
    pub border_px: U16Le,
}

const _: () = assert!(size_of::<AuiSceneHeader>() == 24 && align_of::<AuiSceneHeader>() == 1);
const _: () = assert!(size_of::<AuiNodeRecord>() == 40 && align_of::<AuiNodeRecord>() == 1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AuiSceneError {
    #[error("scene buffer shorter than 24-byte header")]
    TruncatedHeader,
    #[error("invalid AUI scene magic (expected 'AUI1')")]
    InvalidMagic,
    #[error("unsupported AUI scene version {0}")]
    UnsupportedVersion(u16),
    #[error("node count {0} exceeds AUI_MAX_SCENE_NODES")]
    TooManyNodes(u32),
    #[error("scene byte length does not match declared node count")]
    TruncatedNodes,
}

impl AuiNodeRecord {
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub const fn new(
        node_id: u32,
        parent_id: u32,
        kind: u8,
        flags: u8,
        z_index: i16,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        bg_rgba: u32,
        fg_rgba: u32,
        radius_px: u16,
        border_px: u16,
    ) -> Self {
        Self {
            node_id: U32Le::new(node_id),
            parent_id: U32Le::new(parent_id),
            kind,
            flags,
            z_index: I16Le::new(z_index),
            x: I32Le::new(x),
            y: I32Le::new(y),
            w: U32Le::new(w),
            h: U32Le::new(h),
            bg_rgba: U32Le::new(bg_rgba),
            fg_rgba: U32Le::new(fg_rgba),
            radius_px: U16Le::new(radius_px),
            border_px: U16Le::new(border_px),
        }
    }

    #[inline]
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        (self.flags & AUI_FLAG_VISIBLE) != 0
    }

    #[inline]
    #[must_use]
    pub const fn is_interactive(&self) -> bool {
        (self.flags & AUI_FLAG_INTERACTIVE) != 0
    }

    #[inline]
    #[must_use]
    pub fn contains_point(&self, px: i32, py: i32) -> bool {
        let x0 = i64::from(self.x.get());
        let y0 = i64::from(self.y.get());
        let x1 = x0 + i64::from(self.w.get());
        let y1 = y0 + i64::from(self.h.get());
        let tx = i64::from(px);
        let ty = i64::from(py);
        tx >= x0 && tx < x1 && ty >= y0 && ty < y1
    }

    #[inline]
    #[must_use]
    pub fn area(&self) -> u64 {
        u64::from(self.w.get()).saturating_mul(u64::from(self.h.get()))
    }
}

#[must_use]
pub fn encode_scene(
    viewport_w: u32,
    viewport_h: u32,
    frame_seq: u32,
    nodes: &[AuiNodeRecord],
) -> Vec<u8> {
    let header = AuiSceneHeader {
        magic: AUI_SCENE_MAGIC,
        version: U16Le::new(AUI_SCENE_VERSION),
        flags: U16Le::new(0),
        node_count: U32Le::new(u32::try_from(nodes.len()).unwrap_or(u32::MAX)),
        viewport_w: U32Le::new(viewport_w),
        viewport_h: U32Le::new(viewport_h),
        frame_seq: U32Le::new(frame_seq),
    };
    let mut out = Vec::with_capacity(
        size_of::<AuiSceneHeader>() + nodes.len().saturating_mul(size_of::<AuiNodeRecord>()),
    );
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(nodes.as_bytes());
    out
}

pub fn parse_scene(bytes: &[u8]) -> Result<(&AuiSceneHeader, &[AuiNodeRecord]), AuiSceneError> {
    let (header, rest) =
        AuiSceneHeader::ref_from_prefix(bytes).map_err(|_| AuiSceneError::TruncatedHeader)?;
    if header.magic != AUI_SCENE_MAGIC {
        return Err(AuiSceneError::InvalidMagic);
    }
    let version = header.version.get();
    if version != AUI_SCENE_VERSION {
        return Err(AuiSceneError::UnsupportedVersion(version));
    }
    let count = header.node_count.get();
    if count > AUI_MAX_SCENE_NODES {
        return Err(AuiSceneError::TooManyNodes(count));
    }
    let expected = (count as usize).saturating_mul(size_of::<AuiNodeRecord>());
    if rest.len() != expected {
        return Err(AuiSceneError::TruncatedNodes);
    }
    let (nodes, _) = <[AuiNodeRecord]>::ref_from_prefix_with_elems(rest, count as usize)
        .map_err(|_| AuiSceneError::TruncatedNodes)?;
    Ok((header, nodes))
}

pub fn hit_test_scene(bytes: &[u8], px: i32, py: i32) -> Result<Option<u32>, AuiSceneError> {
    let (_, nodes) = parse_scene(bytes)?;
    let mut best: Option<(i16, u32)> = None;
    for node in nodes {
        if !node.is_visible() || !node.is_interactive() || !node.contains_point(px, py) {
            continue;
        }
        let z = node.z_index.get();
        match best {
            None => best = Some((z, node.node_id.get())),
            Some((bz, _)) if z >= bz => best = Some((z, node.node_id.get())),
            Some(_) => {}
        }
    }
    Ok(best.map(|(_, id)| id))
}

pub fn dirty_area_scene(prev_bytes: &[u8], next_bytes: &[u8]) -> Result<u64, AuiSceneError> {
    let (_, prev) = parse_scene(prev_bytes)?;
    let (_, next) = parse_scene(next_bytes)?;
    let mut dirty = 0u64;
    let common = prev.len().min(next.len());
    for i in 0..common {
        if prev[i] != next[i] {
            dirty = dirty.saturating_add(prev[i].area().max(next[i].area()));
        }
    }
    for n in &prev[common..] {
        if n.is_visible() {
            dirty = dirty.saturating_add(n.area());
        }
    }
    for n in &next[common..] {
        if n.is_visible() {
            dirty = dirty.saturating_add(n.area());
        }
    }
    Ok(dirty)
}

/// Declarative Flexbox layout input solved by real `taffy 0.16.0`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutBoxSpec {
    pub id: u32,
    pub direction_row: bool,
    pub width_px: Option<f32>,
    pub height_px: Option<f32>,
    pub gap_px: f32,
    pub padding_px: f32,
    pub children: Vec<LayoutBoxSpec>,
}

/// Solved absolute coordinates from `taffy 0.16.0`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SolvedBox {
    pub id: u32,
    pub rect: AuiRect,
}

#[derive(Debug, Error)]
pub enum LayoutSolveError {
    #[error("taffy layout error: {0}")]
    Taffy(String),
}

/// Run real `taffy 0.16.0` Flexbox layout on a declarative tree and return solved absolute boxes.
pub fn solve_flexbox_layout(
    root_spec: &LayoutBoxSpec,
    viewport_w: f32,
    viewport_h: f32,
) -> Result<Vec<SolvedBox>, LayoutSolveError> {
    let mut tree: TaffyTree<u32> = TaffyTree::new();

    fn insert(
        tree: &mut TaffyTree<u32>,
        spec: &LayoutBoxSpec,
    ) -> Result<taffy::NodeId, LayoutSolveError> {
        let mut child_ids = Vec::with_capacity(spec.children.len());
        for child in &spec.children {
            child_ids.push(insert(tree, child)?);
        }
        let style = Style {
            display: Display::Flex,
            flex_direction: if spec.direction_row {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            size: TaffySize {
                width: spec
                    .width_px
                    .map(Dimension::length)
                    .unwrap_or_else(Dimension::auto),
                height: spec
                    .height_px
                    .map(Dimension::length)
                    .unwrap_or_else(Dimension::auto),
            },
            gap: TaffySize {
                width: LengthPercentage::length(spec.gap_px),
                height: LengthPercentage::length(spec.gap_px),
            },
            padding: TaffyRect {
                left: LengthPercentage::length(spec.padding_px),
                right: LengthPercentage::length(spec.padding_px),
                top: LengthPercentage::length(spec.padding_px),
                bottom: LengthPercentage::length(spec.padding_px),
            },
            margin: TaffyRect {
                left: LengthPercentageAuto::length(0.0),
                right: LengthPercentageAuto::length(0.0),
                top: LengthPercentageAuto::length(0.0),
                bottom: LengthPercentageAuto::length(0.0),
            },
            ..Default::default()
        };
        let node = tree
            .new_with_children(style, &child_ids)
            .map_err(|e| LayoutSolveError::Taffy(format!("{e:?}")))?;
        tree.set_node_context(node, Some(spec.id))
            .map_err(|e| LayoutSolveError::Taffy(format!("{e:?}")))?;
        Ok(node)
    }

    let root = insert(&mut tree, root_spec)?;
    tree.compute_layout(
        root,
        TaffySize {
            width: AvailableSpace::Definite(viewport_w),
            height: AvailableSpace::Definite(viewport_h),
        },
    )
    .map_err(|e| LayoutSolveError::Taffy(format!("{e:?}")))?;

    fn collect(
        tree: &TaffyTree<u32>,
        node: taffy::NodeId,
        ox: f32,
        oy: f32,
        out: &mut Vec<SolvedBox>,
    ) -> Result<(), LayoutSolveError> {
        let layout: &Layout = tree
            .layout(node)
            .map_err(|e| LayoutSolveError::Taffy(format!("{e:?}")))?;
        let abs_x = ox + layout.location.x;
        let abs_y = oy + layout.location.y;
        let id = tree.get_node_context(node).copied().unwrap_or(0);
        out.push(SolvedBox {
            id,
            rect: AuiRect {
                x: abs_x,
                y: abs_y,
                width: layout.size.width,
                height: layout.size.height,
            },
        });
        let children = tree
            .children(node)
            .map_err(|e| LayoutSolveError::Taffy(format!("{e:?}")))?;
        for child in children {
            collect(tree, child, abs_x, abs_y, out)?;
        }
        Ok(())
    }

    let mut solved = Vec::new();
    collect(&tree, root, 0.0, 0.0, &mut solved)?;
    Ok(solved)
}

/// Build a real `accesskit 0.25.2` semantic accessibility tree update from labelled nodes.
#[must_use]
pub fn build_accesskit_update(root_id: u64, items: &[(u64, AkRole, &str)]) -> TreeUpdate {
    let mut nodes = Vec::with_capacity(items.len() + 1);
    let mut root_node = AkNode::new(AkRole::Window);
    let child_ids: Vec<AkNodeId> = items.iter().map(|(id, _, _)| AkNodeId(*id)).collect();
    root_node.set_children(child_ids);
    nodes.push((AkNodeId(root_id), root_node));
    for &(id, role, label) in items {
        let mut node = AkNode::new(role);
        node.set_label(label);
        nodes.push((AkNodeId(id), node));
    }
    TreeUpdate {
        nodes,
        tree: Some(AkTree::new(AkNodeId(root_id))),
        tree_id: accesskit::TreeId::ROOT,
        focus: AkNodeId(root_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_presets_pass_wcag_aa_and_160b_uniform_zerocopy() {
        for preset in [
            AuiPreset::AstryxDark,
            AuiPreset::KumoDark,
            AuiPreset::ViceCitySunset,
            AuiPreset::StudioLight,
            AuiPreset::CosmicDark,
            AuiPreset::ZedOneDark,
        ] {
            let theme = AuiTheme::resolve(preset);
            assert!(theme.passes_wcag_aa(), "preset {preset:?} failed WCAG AA");
            let u = theme.to_uniforms();
            assert_eq!(u.as_bytes().len(), 160);
        }
    }

    #[test]
    fn real_taffy_flexbox_layout_and_accesskit_tree_work_end_to_end() {
        let spec = LayoutBoxSpec {
            id: 1,
            direction_row: true,
            width_px: Some(800.0),
            height_px: Some(100.0),
            gap_px: 16.0,
            padding_px: 12.0,
            children: vec![
                LayoutBoxSpec {
                    id: 2,
                    direction_row: false,
                    width_px: Some(200.0),
                    height_px: Some(48.0),
                    gap_px: 0.0,
                    padding_px: 0.0,
                    children: vec![],
                },
                LayoutBoxSpec {
                    id: 3,
                    direction_row: false,
                    width_px: Some(160.0),
                    height_px: Some(48.0),
                    gap_px: 0.0,
                    padding_px: 0.0,
                    children: vec![],
                },
            ],
        };
        let boxes = solve_flexbox_layout(&spec, 1280.0, 720.0).expect("taffy layout");
        assert_eq!(boxes.len(), 3);
        assert_eq!(boxes[1].rect.x, 12.0);
        assert_eq!(boxes[2].rect.x, 228.0); // 12 + 200 + 16 gap

        let ak = build_accesskit_update(1, &[(2, AkRole::Button, "Deploy")]);
        assert_eq!(ak.nodes.len(), 2);
    }
}
