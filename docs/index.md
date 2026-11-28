---
title: AUI Documentation
description: Pure-Rust and Bun zero-copy UI, design system, and AI-first web documentation runtime.
section: Getting Started
order: 1
lang: en
---

# AUI Documentation

AUI compiles declarative UI specs and Markdown documentation into semantic HTML5, OKLCH `light-dark()` tokens, Naga-validated WebGPU WGSL shaders, and AI-first discovery endpoints.

## Highlights

- Pure Rust (`#![forbid(unsafe_code)]`) with zero embedded JavaScript engines
- Semantic HTML5, JSON-LD (`TechArticle`, `BreadcrumbList`, `WebSite`), `sitemap.xml`, `robots.txt`, and Atom `feed.xml`
- AI-First endpoints: `/llms.txt`, `/llms-full.txt`, per-page `*.md` mirrors, `/.well-known/agent.json`, and `/.well-known/mcp.json`

## Quick Start

```bash
aui docs build docs dist/docs --origin https://docs.aui.dev --title "AUI Docs"
```
