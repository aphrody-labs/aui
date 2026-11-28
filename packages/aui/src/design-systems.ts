/**
 * Pluggable November-2026 upstream design systems & motion adapters:
 * Real `@astryxdesign/core`, `@cloudflare/kumo`, `@phosphor-icons/react`, `motion`, and `@json-render/react`.
 */

import * as AstryxCore from "@astryxdesign/core";
import * as Kumo from "@cloudflare/kumo";
import * as JsonRenderReact from "@json-render/react";
import * as PhosphorIcons from "@phosphor-icons/react";
import * as Motion from "motion/react";

export { AstryxCore, JsonRenderReact, Kumo, Motion, PhosphorIcons };

export type AuiDesignSystemId = "astryx-dark" | "kumo-dark" | "vice-city-sunset" | "studio-light" | "cosmic-dark" | "zed-one-dark";

export const AUI_UPSTREAM_ECOSYSTEM = {
  astryx: Boolean(AstryxCore),
  kumo: Boolean(Kumo),
  jsonRenderReact: Boolean(JsonRenderReact),
  phosphorIcons: Boolean(PhosphorIcons),
  motion: Boolean(Motion),
} as const;
