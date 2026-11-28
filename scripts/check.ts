#!/usr/bin/env bun
/**
 * AUI repository gatekeeper (`bun scripts/check.ts`):
 * - Verifies exact `oven-sh/bun` layout (zero root `src/` dir)
 * - Verifies zero JSC/WebKit/V8/QuickJS in `Cargo.lock`
 * - Runs Rust clippy + test + build + Bun typecheck + test + live CLI checks
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

const ROOT = resolve(dirname(Bun.fileURLToPath(import.meta.url)), "..");

if (existsSync(resolve(ROOT, "src"))) {
  console.error("[aui] FAILED: root `src/` directory is forbidden (use `crates/` + `packages/`)");
  process.exit(1);
}

const lock = readFileSync(resolve(ROOT, "Cargo.lock"), "utf8");
const banned = [...lock.matchAll(/^name = "(v8|rusty_v8|rquickjs|quickjs|deno_core|javascriptcore|webkit|boa_engine|jsc)"$/gm)];
if (banned.length > 0) {
  console.error(`[aui] FAILED: banned embedded JS engine in Cargo.lock: ${banned.map((m) => m[1]).join(", ")}`);
  process.exit(1);
}

for (const cmd of [
  ["cargo", "clippy", "--workspace", "--all-targets", "--no-deps", "--", "-D", "warnings"],
  ["cargo", "test", "--workspace"],
  ["cargo", "build", "-p", "aui_abi", "-p", "aui_cli"],
  ["bun", "run", "typecheck"],
  ["bun", "run", "test"],
]) {
  const proc = Bun.spawnSync(cmd, { cwd: ROOT, stdout: "inherit", stderr: "inherit" });
  if (proc.exitCode !== 0) process.exit(proc.exitCode);
}

console.log(JSON.stringify({ ok: true, zeroRootSrc: true, zeroJsEngines: true }));
