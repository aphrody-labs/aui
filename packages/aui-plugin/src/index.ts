import { openAuiAbi, resolveAuiAbiPath } from "@aphrody/aui/ffi";
import type { BunPlugin } from "bun";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export interface AuiPluginOptions {
  abiLibraryPath?: string;
}

/**
 * Real Bun.plugin & Bun.build plugin:
 * - `.wgsl` -> validated LIVE by REAL `naga 30.0.2` inside `libaui_abi.so` (fails build on invalid WGSL / legacy GLSL)
 * - `.aui.json` -> compiled LIVE through Anti-Slop gate + Naga + Taffy 0.16 into SSR HTML5/CSS/JS/WGSL/scene bytes
 * - `aui:native` -> virtual module exposing `openAuiAbi` pre-bound to the built `libaui_abi.so`
 */
export function auiBunPlugin(options: AuiPluginOptions = {}): BunPlugin {
  const ffiPath = resolve(import.meta.dir, "..", "..", "aui", "src", "ffi.ts");
  return {
    name: "aphrody-aui-bun-plugin",
    setup(build) {
      build.onResolve({ filter: /^aui:native$/ }, () => ({
        path: "aui:native",
        namespace: "aui-native",
      }));

      build.onLoad({ filter: /.*/, namespace: "aui-native" }, () => {
        const libPath = resolveAuiAbiPath(options.abiLibraryPath);
        return {
          contents: [
            `import { openAuiAbi as _openAuiAbi } from ${JSON.stringify(ffiPath)};`,
            `const DEFAULT_LIB = ${JSON.stringify(libPath)};`,
            `export function openAuiAbi(p) { return _openAuiAbi(p ?? Bun.env.AUI_ABI_LIB ?? DEFAULT_LIB); }`,
          ].join("\n"),
          loader: "ts",
        };
      });

      build.onLoad({ filter: /\.wgsl$/ }, (args) => {
        const source = readFileSync(args.path, "utf8");
        const abi = openAuiAbi(options.abiLibraryPath);
        try {
          const fp = abi.wgslValidateNaga(source);
          if (fp === 0n) {
            throw new Error(
              `[aui-plugin] Real Naga 30.0.2 rejected WGSL shader ${args.path}`,
            );
          }
          const fpHex = `0x${fp.toString(16)}`;
          return {
            contents: [
              `export const source = ${JSON.stringify(source)};`,
              `export const fingerprint = ${JSON.stringify(fpHex)};`,
              `export default { source, fingerprint };`,
            ].join("\n"),
            loader: "ts",
          };
        } finally {
          abi.close();
        }
      });

      build.onLoad({ filter: /\.aui\.json$/ }, (args) => {
        const spec = JSON.parse(readFileSync(args.path, "utf8")) as Record<string, unknown>;
        const abi = openAuiAbi(options.abiLibraryPath);
        try {
          const bundle = abi.compilePage(spec);
          return {
            contents: [
              `export const html = ${JSON.stringify(bundle.html)};`,
              `export const css = ${JSON.stringify(bundle.css)};`,
              `export const clientJs = ${JSON.stringify(bundle.client_js)};`,
              `export const wgsl = ${JSON.stringify(bundle.wgsl)};`,
              `export const sceneBytes = new Uint8Array(${JSON.stringify(bundle.scene_bytes)});`,
              `export const accesskitNodeCount = ${bundle.accesskit_node_count};`,
              `export default { html, css, clientJs, wgsl, sceneBytes, accesskitNodeCount };`,
            ].join("\n"),
            loader: "ts",
          };
        } finally {
          abi.close();
        }
      });
    },
  };
}
