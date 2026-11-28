import { dlopen, FFIType, ptr, suffix } from "bun:ffi";
import { existsSync } from "node:fs";
import { resolve } from "node:path";

export function resolveAuiAbiPath(explicitPath?: string): string {
  if (explicitPath) return explicitPath;
  if (Bun.env.AUI_ABI_LIB) return Bun.env.AUI_ABI_LIB;
  const libName = process.platform === "win32" ? `aui_abi.${suffix}` : `libaui_abi.${suffix}`;
  const repoRoot = resolve(import.meta.dir, "..", "..", "..");
  for (const profile of ["debug", "release-thin", "release", "dist"]) {
    const p = resolve(repoRoot, "target", profile, libName);
    if (existsSync(p)) return p;
  }
  throw new Error(`aui_abi library not found (${libName}); run 'cargo build -p aui_abi'.`);
}

export interface CompiledAuiPageBundle {
  html: string;
  css: string;
  client_js: string;
  wgsl: string;
  wgsl_reflection: {
    entry_points: Array<{ stage: string; name: string }>;
    bindings: Array<{ group: number; binding: number }>;
    fingerprint: number;
    normalized_wgsl: string;
  };
  llms_txt: string;
  agent_json: string;
  scene_bytes: number[];
  accesskit_node_count: number;
}

export interface AuiAbiClient {
  readonly libraryPath: string;
  abiVersion(): number;
  wyhash64(data: Uint8Array, seed?: bigint): bigint;
  contrastX100(fgRgb: number, bgRgb: number): number;
  oklabLerpRgb(c1Rgb: number, c2Rgb: number, t: number): number;
  wgslValidateNaga(wgsl: Uint8Array | string): bigint;
  sceneValidate(scene: Uint8Array): number;
  sceneHitTest(scene: Uint8Array, px: number, py: number): number;
  sceneDirtyArea(prevScene: Uint8Array, nextScene: Uint8Array): number;
  compilePage(pageSpec: Record<string, unknown>): CompiledAuiPageBundle;
  close(): void;
}

export function openAuiAbi(explicitPath?: string): AuiAbiClient {
  const libraryPath = resolveAuiAbiPath(explicitPath);
  const lib = dlopen(libraryPath, {
    aui_abi_version: { args: [], returns: FFIType.u32 },
    aui_wyhash64: { args: [FFIType.ptr, FFIType.u64, FFIType.u64], returns: FFIType.u64 },
    aui_contrast_x100: { args: [FFIType.u32, FFIType.u32], returns: FFIType.u32 },
    aui_oklab_lerp_rgb: { args: [FFIType.u32, FFIType.u32, FFIType.u32], returns: FFIType.u32 },
    aui_wgsl_validate_naga: { args: [FFIType.ptr, FFIType.u64], returns: FFIType.u64 },
    aui_scene_validate: { args: [FFIType.ptr, FFIType.u64], returns: FFIType.i32 },
    aui_scene_hit_test: { args: [FFIType.ptr, FFIType.u64, FFIType.i32, FFIType.i32], returns: FFIType.i64 },
    aui_scene_dirty_area: {
      args: [FFIType.ptr, FFIType.u64, FFIType.ptr, FFIType.u64],
      returns: FFIType.i64,
    },
    aui_compile_page_json: {
      args: [FFIType.ptr, FFIType.u64, FFIType.ptr, FFIType.u64],
      returns: FFIType.i64,
    },
  });

  return {
    libraryPath,
    abiVersion: () => lib.symbols.aui_abi_version(),
    wyhash64: (data, seed = 0n) =>
      BigInt(lib.symbols.aui_wyhash64(data.byteLength > 0 ? ptr(data) : null, BigInt(data.byteLength), seed)),
    contrastX100: (fgRgb, bgRgb) => lib.symbols.aui_contrast_x100(fgRgb >>> 0, bgRgb >>> 0),
    oklabLerpRgb: (c1Rgb, c2Rgb, t) =>
      lib.symbols.aui_oklab_lerp_rgb(c1Rgb >>> 0, c2Rgb >>> 0, Math.round(Math.max(0, Math.min(1, t)) * 1000)),
    wgslValidateNaga: (wgsl) => {
      const bytes = typeof wgsl === "string" ? new TextEncoder().encode(wgsl) : wgsl;
      if (bytes.byteLength === 0) return 0n;
      return BigInt(lib.symbols.aui_wgsl_validate_naga(ptr(bytes), BigInt(bytes.byteLength)));
    },
    sceneValidate: (scene) =>
      scene.byteLength === 0 ? -1 : lib.symbols.aui_scene_validate(ptr(scene), BigInt(scene.byteLength)),
    sceneHitTest: (scene, px, py) =>
      scene.byteLength === 0
        ? -2
        : Number(lib.symbols.aui_scene_hit_test(ptr(scene), BigInt(scene.byteLength), px | 0, py | 0)),
    sceneDirtyArea: (prevScene, nextScene) =>
      prevScene.byteLength === 0 || nextScene.byteLength === 0
        ? -1
        : Number(
            lib.symbols.aui_scene_dirty_area(
              ptr(prevScene),
              BigInt(prevScene.byteLength),
              ptr(nextScene),
              BigInt(nextScene.byteLength),
            ),
          ),
    compilePage: (pageSpec) => {
      const input = new TextEncoder().encode(JSON.stringify(pageSpec));
      let outBuf = new Uint8Array(64 * 1024);
      let written = Number(
        lib.symbols.aui_compile_page_json(
          ptr(input),
          BigInt(input.byteLength),
          ptr(outBuf),
          BigInt(outBuf.byteLength),
        ),
      );
      if (written < -10) {
        const needed = -written;
        outBuf = new Uint8Array(needed);
        written = Number(
          lib.symbols.aui_compile_page_json(
            ptr(input),
            BigInt(input.byteLength),
            ptr(outBuf),
            BigInt(outBuf.byteLength),
          ),
        );
      }
      if (written < 0) {
        throw new Error(`aui_compile_page_json failed with code ${written} (anti-slop, WGSL, or schema error)`);
      }
      return JSON.parse(new TextDecoder().decode(outBuf.subarray(0, written))) as CompiledAuiPageBundle;
    },
    close: () => lib.close(),
  };
}
