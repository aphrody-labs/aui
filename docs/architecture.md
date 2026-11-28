# AUI — A Bun for UI · A Bun for Design · An Agents Design UI

Byte-exact `oven-sh/bun` workspace structure (`crates/`, `packages/`, `test/`, `bench/`, `scripts/`, `docs/`, zero root `src/`, zero JSC/WebKit/V8) with a single unified `aui` binary.

## Architecture
- `crates/aui_core`: Zero-copy `google/zerocopy 0.8` binary UI kernel + real `taffy 0.16.0` Flexbox/Grid layout + real `accesskit 0.25.2` A11y tree + OKLCH/WCAG 2.2 AA + 160B WebGPU `AuiThemeUniforms`.
- `crates/aui_wgsl`: Real `naga 30.0.2` WGSL parser, full validator, binding/entrypoint reflector, and emitter (0 regex hacks, 0 WebGL).
- `crates/aui_macros`: Compile-time anti-slop procedural macros (`aui_wgsl!`, `aui_view!`) failing `rustc` on invalid WGSL, hardcoded hex colors, slop copy, unlabelled interactive controls, or clickable `div`s.
- `crates/aui_compiler`: W3C / Modern Web Guidance + Multi-Protocol compiler (SSR HTML5, Tailwind v4 `@theme`, client hydration + WebGPU JS, `llms.txt`, `/.well-known/agent.json`, JSON-LD, zerocopy gRPC/HTTP3, GraphQL, REST, AG-UI SSE).
- `crates/aui_backends`: Deduplicated feature-gated real upstream adapters (`gpui`, `gpui-component`, `egui`, `iced_core`, `dioxus`, `bevy_ecs`/`bevy_app`, `wgpu 30`, `winit 0.30`).
- `crates/aui_abi`: Audited `cdylib` (`libaui_abi.so`) for Bun `bun:ffi`.
- `crates/aui_cli`: Unified `aui` CLI (`doctor`, `wgsl`, `compile`, `serve`).
- `packages/aui` & `packages/aui-plugin`: Fullstack `@base-ui/react 1.9`, `tailwindcss 4.3`, `@cloudflare/kumo`, `@astryxdesign/core`, `@json-render/{core,react}`, `@ag-ui/core`, `@phosphor-icons/react`, `motion`, React 19 SSR, and real `Bun.plugin` / `Bun.build` plugin.
