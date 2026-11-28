---
title: Architecture & Zero-Copy Layout
description: How AUI unifies Taffy flexbox, AccessKit accessibility, Naga WGSL, and zerocopy scene encoding.
section: Architecture
order: 2
lang: en
---

# Architecture & Zero-Copy Layout

Every AUI surface compiles down to deterministic binary records validated at compile time.

## Pipeline

- `aui_core`: `#[repr(C)]` `zerocopy` theme uniforms, `taffy` layout solver, `accesskit` tree builder
- `aui_wgsl`: real `naga` WGSL parser, validator, and reflection engine
- `aui_compiler`: W3C SSR HTML5, anti-slop gate, and static/live AI-first docs generator
- `aui_cli`: single unified binary (`doctor`, `wgsl`, `compile`, `serve`, `docs build`)
