//! Audited C ABI (`cdylib` / `rlib`) for `aui`:
//! - All upstream crates (`aui_core`, `aui_wgsl`, `aui_compiler`) enforce `#![forbid(unsafe_code)]`.
//! - All raw-pointer reads route through `ffi_slice` with proof-grade `// SAFETY:` comments.

use std::slice;

use aui_compiler::{AuiPageSpec, compile_page};
use aui_core::{AuiColor, dirty_area_scene, hit_test_scene, parse_scene, wyhash64};
use aui_wgsl::validate_and_reflect_wgsl;
use libc::size_t;

pub const AUI_ABI_VERSION: u32 = 1 << 16;

/// # Safety
/// If `len > 0` and `!ptr.is_null()` and `len <= isize::MAX as usize`, `ptr` must point to
/// `len` readable, initialized, immutable bytes for lifetime `'a`.
#[inline]
unsafe fn ffi_slice<'a>(ptr: *const u8, len: size_t) -> Result<&'a [u8], ()> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() || len > isize::MAX as usize {
        return Err(());
    }
    // SAFETY: `!ptr.is_null()`, `align_of::<u8>() == 1`, `len <= isize::MAX as usize`,
    // and caller preconditions guarantee valid initialized immutable memory for `'a`.
    Ok(unsafe { slice::from_raw_parts(ptr, len) })
}

#[unsafe(no_mangle)]
pub extern "C" fn aui_abi_version() -> u32 {
    AUI_ABI_VERSION
}

/// # Safety
/// Caller must pass a valid readable buffer of `len` bytes when `len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_wyhash64(ptr: *const u8, len: size_t, seed: u64) -> u64 {
    // SAFETY: Discharged by caller contract for the duration of this call; slice does not escape.
    let bytes = unsafe { ffi_slice(ptr, len) }.unwrap_or(&[]);
    wyhash64(bytes, seed)
}

#[unsafe(no_mangle)]
pub extern "C" fn aui_contrast_x100(fg_rgb: u32, bg_rgb: u32) -> u32 {
    let fg = AuiColor::from_hex24(fg_rgb);
    let bg = AuiColor::from_hex24(bg_rgb);
    (fg.contrast_ratio(bg).clamp(1.0, 21.0) * 100.0).round() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn aui_oklab_lerp_rgb(c1_rgb: u32, c2_rgb: u32, t_x1000: u32) -> u32 {
    let c1 = AuiColor::from_hex24(c1_rgb);
    let c2 = AuiColor::from_hex24(c2_rgb);
    let t = f64::from(t_x1000.min(1000)) / 1000.0;
    c1.lerp_oklab(c2, t).to_hex24()
}

/// Validate a WGSL shader buffer via REAL `naga 30.0.2`. Returns non-zero fingerprint or `0` on error.
///
/// # Safety
/// Caller must pass a valid readable UTF-8 buffer of `len` bytes when `len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_wgsl_validate_naga(ptr: *const u8, len: size_t) -> u64 {
    if len == 0 {
        return 0;
    }
    // SAFETY: Discharged by caller contract for the duration of this call; slice does not escape.
    let Ok(bytes) = (unsafe { ffi_slice(ptr, len) }) else {
        return 0;
    };
    let Ok(src) = std::str::from_utf8(bytes) else {
        return 0;
    };
    validate_and_reflect_wgsl(src)
        .map(|r| r.fingerprint)
        .unwrap_or(0)
}

/// Validate a zero-copy `AuiSceneHeader || AuiNodeRecord[N]` buffer.
///
/// # Safety
/// Caller must pass a valid readable buffer of `len` bytes when `len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_scene_validate(ptr: *const u8, len: size_t) -> i32 {
    if len == 0 {
        return -1;
    }
    // SAFETY: Discharged by caller contract for the duration of this call; slice does not escape.
    let Ok(bytes) = (unsafe { ffi_slice(ptr, len) }) else {
        return -1;
    };
    match parse_scene(bytes) {
        Ok((_, nodes)) => i32::try_from(nodes.len()).unwrap_or(i32::MAX),
        Err(_) => -2,
    }
}

/// # Safety
/// Caller must pass a valid readable buffer of `len` bytes when `len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_scene_hit_test(ptr: *const u8, len: size_t, px: i32, py: i32) -> i64 {
    if len == 0 {
        return -2;
    }
    // SAFETY: Discharged by caller contract for the duration of this call; slice does not escape.
    let Ok(bytes) = (unsafe { ffi_slice(ptr, len) }) else {
        return -2;
    };
    match hit_test_scene(bytes, px, py) {
        Ok(Some(id)) => i64::from(id),
        Ok(None) => -1,
        Err(_) => -2,
    }
}

/// # Safety
/// Caller must pass valid readable buffers for both scenes when their lengths are non-zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_scene_dirty_area(
    prev_ptr: *const u8,
    prev_len: size_t,
    next_ptr: *const u8,
    next_len: size_t,
) -> i64 {
    if prev_len == 0 || next_len == 0 {
        return -1;
    }
    // SAFETY: Discharged by caller contract for both slices for the duration of this call.
    let (Ok(prev), Ok(next)) = (unsafe { ffi_slice(prev_ptr, prev_len) }, unsafe {
        ffi_slice(next_ptr, next_len)
    }) else {
        return -1;
    };
    match dirty_area_scene(prev, next) {
        Ok(area) => i64::try_from(area).unwrap_or(i64::MAX),
        Err(_) => -1,
    }
}

/// Compile an `AuiPageSpec` JSON buffer through anti-slop gate + real Naga + real Taffy into
/// `out_ptr` (up to `out_cap` bytes of compiled JSON bundle). Returns written byte length or `< 0`.
///
/// # Safety
/// `json_ptr` must be readable for `json_len` bytes; `out_ptr` must be writable for `out_cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn aui_compile_page_json(
    json_ptr: *const u8,
    json_len: size_t,
    out_ptr: *mut u8,
    out_cap: size_t,
) -> i64 {
    if json_len == 0 || out_ptr.is_null() || out_cap == 0 || out_cap > isize::MAX as usize {
        return -1;
    }
    // SAFETY: Caller contract guarantees `json_ptr` is readable for `json_len` bytes.
    let Ok(json_bytes) = (unsafe { ffi_slice(json_ptr, json_len) }) else {
        return -1;
    };
    let Ok(spec) = serde_json::from_slice::<AuiPageSpec>(json_bytes) else {
        return -2;
    };
    let Ok(bundle) = compile_page(&spec) else {
        return -3;
    };
    let Ok(encoded) = serde_json::to_vec(&bundle) else {
        return -4;
    };
    if encoded.len() > out_cap {
        return -(i64::try_from(encoded.len()).unwrap_or(i64::MAX));
    }
    // SAFETY: `out_ptr` is non-null, `out_cap <= isize::MAX`, and `encoded.len() <= out_cap`
    // within caller-owned writable buffer.
    let out_slice = unsafe { slice::from_raw_parts_mut(out_ptr, encoded.len()) };
    out_slice.copy_from_slice(&encoded);
    i64::try_from(encoded.len()).unwrap_or(-6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aui_core::AuiPreset;
    use aui_wgsl::default_theme_surface_wgsl;

    #[test]
    fn c_abi_naga_and_compiler_roundtrip() {
        assert_eq!(aui_abi_version(), AUI_ABI_VERSION);
        assert_eq!(aui_contrast_x100(0xFFFFFF, 0x000000), 2100);
        let wgsl = default_theme_surface_wgsl(AuiPreset::AstryxDark);
        // SAFETY: `wgsl` is a live String buffer valid for `wgsl.len()` bytes.
        let fp = unsafe { aui_wgsl_validate_naga(wgsl.as_ptr(), wgsl.len()) };
        assert_ne!(fp, 0);
        let bad = b"void main() { gl_FragColor = vec4(1.0); }";
        // SAFETY: static literal valid for `bad.len()` bytes.
        let bad_fp = unsafe { aui_wgsl_validate_naga(bad.as_ptr(), bad.len()) };
        assert_eq!(bad_fp, 0);

        // Exact-size FFI retry protocol: undersized buffer returns -(required_len)
        let page = serde_json::json!({
            "title": "AUI FFI Retry",
            "description": "Tests exact-size FFI buffer negotiation",
            "origin_url": "https://aui.dev",
            "root": {
                "id": "root",
                "kind": "surface",
                "label": "Main",
                "children": [
                    { "id": "hero", "kind": "h1", "label": "AUI FFI Retry" }
                ]
            }
        })
        .to_string();
        let mut tiny = [0u8; 16];
        // SAFETY: `page` and `tiny` are valid buffers for their lengths.
        let ret = unsafe {
            aui_compile_page_json(page.as_ptr(), page.len(), tiny.as_mut_ptr(), tiny.len())
        };
        assert!(ret < -16, "expected -(required_len), got {ret}");
        let needed = usize::try_from(-ret).expect("positive needed size");
        let mut exact = vec![0u8; needed];
        // SAFETY: `page` and `exact` are valid buffers for their lengths.
        let written = unsafe {
            aui_compile_page_json(page.as_ptr(), page.len(), exact.as_mut_ptr(), exact.len())
        };
        assert_eq!(written, -ret);
    }
}
