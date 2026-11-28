import {
  BaseUi,
  compileAgUiPage,
  EventType,
  openAuiAbi,
  renderDefaultAuiShowcaseSsr,
} from "@aphrody/aui";
import { auiBunPlugin } from "@aphrody/aui-plugin";
import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

describe("AUI — Bun for UI, Design, and Agents Design UI (end-to-end live verification)", () => {
  test("real @base-ui/react 1.9 + React 19 SSR + Tailwind v4 CVA render valid W3C HTML5", () => {
    expect(BaseUi.Button).toBeDefined();
    expect(BaseUi.Dialog).toBeDefined();
    expect(BaseUi.Tabs).toBeDefined();
    expect(BaseUi.Select).toBeDefined();

    const html = renderDefaultAuiShowcaseSsr();
    expect(html).toContain('data-slot="surface"');
    expect(html).toContain('data-slot="button"');
    expect(html).toContain("bg-primary");
    expect(html).toContain("Launch Workspace");
  });

  test("real Naga 30.0.2 FFI validates WGSL, rejects GLSL & type errors, and AG-UI compiler enforces anti-slop", () => {
    const abi = openAuiAbi();
    try {
      expect(abi.abiVersion()).toBe(1 << 16);
      expect(abi.contrastX100(0xffffff, 0x000000)).toBe(2100);

      const validWgsl = `
        @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
          return vec4<f32>(0.0, 0.0, 0.0, 1.0);
        }
        @fragment fn fs() -> @location(0) vec4<f32> {
          return vec4<f32>(0.2, 0.5, 1.0, 1.0);
        }
      `;
      expect(abi.wgslValidateNaga(validWgsl)).not.toBe(0n);
      // Real Naga rejects both GLSL AND WGSL type mismatches!
      expect(abi.wgslValidateNaga("void main() { gl_FragColor = vec4(1.0); }")).toBe(0n);
      expect(abi.wgslValidateNaga("@fragment fn fs() -> @location(0) vec4<f32> { return 42u; }")).toBe(0n);
    } finally {
      abi.close();
    }

    const { event, compiled } = compileAgUiPage({
      title: "AUI Agent Surface",
      description: "Live compiled AG-UI zero-copy surface",
      preset: "astryx-dark",
      lang: "en",
      origin_url: "https://aui.aphrody.com",
      root: {
        id: "root",
        kind: "surface",
        label: "Control Plane",
        variant: "default",
        children: [
          { id: "h1", kind: "h1", label: "Agent Design Studio", variant: "default", children: [] },
          { id: "go", kind: "button", label: "Apply Changes", variant: "primary", children: [] },
        ],
      },
    });
    expect(event.type).toBe(EventType.STATE_SNAPSHOT);
    expect(compiled.html).toContain("<!DOCTYPE html>");
    expect(compiled.css).toContain("@theme {");
    expect(compiled.scene_bytes.slice(0, 4)).toEqual([0x41, 0x55, 0x49, 0x31]); // "AUI1"

    // Anti-slop gate MUST reject banned slop copy via FFI!
    expect(() =>
      compileAgUiPage({
        title: "Slop Test",
        description: "Should fail anti-slop gate",
        preset: "astryx-dark",
        lang: "en",
        origin_url: "https://aui.aphrody.com",
        root: {
          id: "root",
          kind: "surface",
          label: "Workspace",
          variant: "default",
          children: [
            { id: "h1", kind: "h1", label: "Lorem ipsum", variant: "default", children: [] },
          ],
        },
      }),
    ).toThrow();
  });

  test("real Bun.build plugin validates .wgsl via Naga 30.0.2 and compiles .aui.json + aui:native", async () => {
    const dir = mkdtempSync(join(tmpdir(), "aui-plugin-e2e-"));
    try {
      writeFileSync(
        join(dir, "bg.wgsl"),
        "@fragment fn fs_bg() -> @location(0) vec4<f32> { return vec4<f32>(0.1, 0.2, 0.3, 1.0); }",
      );
      writeFileSync(
        join(dir, "home.aui.json"),
        JSON.stringify({
          title: "AUI Bundled App",
          description: "Zero-copy bundled W3C + WebGPU app",
          preset: "kumo-dark",
          lang: "en",
          origin_url: "https://aui.aphrody.com",
          root: {
            id: "shell",
            kind: "surface",
            label: "Main",
            variant: "default",
            children: [
              { id: "title", kind: "h1", label: "AUI Live Build", variant: "default", children: [] },
              { id: "run", kind: "button", label: "Run Check", variant: "primary", children: [] },
            ],
          },
        }),
      );
      writeFileSync(
        join(dir, "entry.ts"),
        [
          `import shader from "./bg.wgsl";`,
          `import page from "./home.aui.json";`,
          `import { openAuiAbi } from "aui:native";`,
          `export function verify() {`,
          `  const abi = openAuiAbi();`,
          `  try {`,
          `    return {`,
          `      fp: shader.fingerprint,`,
          `      nodes: abi.sceneValidate(page.sceneBytes),`,
          `      hasDoctype: page.html.includes("<!DOCTYPE html>"),`,
          `      accesskitNodes: page.accesskitNodeCount,`,
          `    };`,
          `  } finally { abi.close(); }`,
          `}`,
        ].join("\n"),
      );

      const built = await Bun.build({
        entrypoints: [join(dir, "entry.ts")],
        outdir: join(dir, "out"),
        target: "bun",
        plugins: [auiBunPlugin()],
      });
      expect(built.success).toBe(true);
      const mod = (await import(built.outputs[0]!.path)) as {
        verify: () => { fp: string; nodes: number; hasDoctype: boolean; accesskitNodes: number };
      };
      const res = mod.verify();
      expect(res.fp.startsWith("0x")).toBe(true);
      expect(res.nodes).toBe(3);
      expect(res.hasDoctype).toBe(true);
      expect(res.accesskitNodes).toBe(4);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  test("live `aui serve` binary serves real W3C HTML5, CSS, JS, WGSL, REST, GraphQL, gRPC, AG-UI SSE, llms.txt, and agent.json over TCP", async () => {
    const proc = Bun.spawn(["./target/debug/aui", "serve", "127.0.0.1:0", "10"], {
      cwd: process.cwd(),
      stdout: "pipe",
      stderr: "pipe",
    });
    const reader = proc.stdout.getReader();
    let line = "";
    const dec = new TextDecoder();
    while (!line.includes("\n")) {
      const { value, done } = await reader.read();
      if (done) break;
      line += dec.decode(value, { stream: true });
    }
    reader.releaseLock();
    const { listening } = JSON.parse(line.trim()) as { listening: string };
    expect(listening.startsWith("http://127.0.0.1:")).toBe(true);

    const htmlRes = await fetch(`${listening}/`);
    expect(htmlRes.status).toBe(200);
    expect(htmlRes.headers.get("cross-origin-opener-policy")).toBe("same-origin");
    expect(htmlRes.headers.get("cross-origin-embedder-policy")).toBe("require-corp");
    expect(await htmlRes.text()).toContain("<!DOCTYPE html>");

    expect(await (await fetch(`${listening}/aui.css`)).text()).toContain("@theme {");
    expect(await (await fetch(`${listening}/aui-client.js`)).text()).toContain("navigator.gpu");
    expect(await (await fetch(`${listening}/aui.wgsl`)).text()).toContain("@fragment");
    expect(await (await fetch(`${listening}/llms.txt`)).text()).toContain("GraphQL");
    const agent = (await (await fetch(`${listening}/.well-known/agent.json`)).json()) as { protocols: string[] };
    expect(agent.protocols).toContain("webgpu-wgsl");
    const health = (await (await fetch(`${listening}/api/health`)).json()) as { ok: boolean };
    expect(health.ok).toBe(true);
    const gql = (await (await fetch(`${listening}/graphql`)).json()) as { data: { aui: { version: string } } };
    expect(gql.data.aui.version).toBe("0.1.0");

    const grpcBuf = new Uint8Array(await (await fetch(`${listening}/grpc`)).arrayBuffer());
    expect(grpcBuf[0]).toBe(0); // uncompressed gRPC frame header
    const grpcLen = new DataView(grpcBuf.buffer).getUint32(1, false);
    expect(grpcBuf.byteLength).toBe(5 + grpcLen);

    const sse = await (await fetch(`${listening}/ag-ui/stream`)).text();
    expect(sse).toContain("event: STATE_SNAPSHOT");

    expect(await proc.exited).toBe(0);
  });
});
