/**
 * Fullstack React 19 + Base UI SSR renderer producing real W3C HTML5 documents.
 */

import type * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { AuiButton, AuiSurface } from "./components.tsx";

export function renderAuiReactSsr(element: React.ReactElement): string {
  return renderToStaticMarkup(element);
}

export function renderDefaultAuiShowcaseSsr(): string {
  return renderAuiReactSsr(
    <AuiSurface>
      <h1>AUI Base UI + Tailwind v4 + WebGPU Runtime</h1>
      <AuiButton variant="primary" size="md">
        Launch Workspace
      </AuiButton>
    </AuiSurface>,
  );
}
