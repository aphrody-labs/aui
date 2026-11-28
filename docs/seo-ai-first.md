---
title: SEO & AI-First Specification
description: Complete SEO, structured data, and LLM/MCP discovery contract emitted by aui docs build.
section: Reference
order: 3
lang: en
---

# SEO & AI-First Specification

Every compiled page ships full machine-readable metadata for search engines and coding agents.

## Emitted Artifacts

- `/llms.txt` and `/llms-full.txt` following the llmstxt.org standard
- `/<slug>.md` raw Markdown mirrors linked via `<link rel="alternate" type="text/markdown">`
- `/search-index.json` powering instant `⌘K` client search
- `/.well-known/agent.json` and `/.well-known/mcp.json` (MCP `2026-07-28`)
- `/sitemap.xml`, `/robots.txt`, and `/feed.xml`
