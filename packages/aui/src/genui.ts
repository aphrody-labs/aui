/**
 * Real AG-UI (`@ag-ui/core 1.0.5`) + Vercel Labs JSON UI (`@json-render/core 0.23.2`) + A2UI v2.0
 * bridge compiling agent-generated UI specs through native Rust `libaui_abi` (anti-slop + Naga + Taffy).
 */

import { EventType, type StateSnapshotEvent } from "@ag-ui/core";
import { defineCatalog } from "@json-render/core";
import { openAuiAbi, type CompiledAuiPageBundle } from "./ffi.ts";

export { defineCatalog, EventType };

export interface AgUiSurfaceSnapshot {
  readonly event: StateSnapshotEvent;
  readonly compiled: CompiledAuiPageBundle;
}

export function compileAgUiPage(
  pageSpec: Record<string, unknown>,
  explicitAbiPath?: string,
): AgUiSurfaceSnapshot {
  const abi = openAuiAbi(explicitAbiPath);
  try {
    const compiled = abi.compilePage(pageSpec);
    const event: StateSnapshotEvent = {
      type: EventType.STATE_SNAPSHOT,
      snapshot: {
        wgslFingerprint: `0x${compiled.wgsl_reflection.fingerprint.toString(16)}`,
        sceneByteLength: compiled.scene_bytes.length,
        accesskitNodeCount: compiled.accesskit_node_count,
      },
    };
    return { event, compiled };
  } finally {
    abi.close();
  }
}
