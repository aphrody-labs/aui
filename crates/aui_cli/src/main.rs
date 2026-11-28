//! Single unified `aui` binary ("A Bun for UI · A Bun for Design · An Agents Design UI").
//!
//! Uses compile-time `aui_wgsl!` & `aui_view!` anti-slop proc-macros AND serves live W3C SSR HTML5,
//! Tailwind v4 CSS, hydration JS, Naga-validated WGSL, REST JSON, GraphQL, binary gRPC, AG-UI SSE,
//! `llms.txt`, and `/.well-known/agent.json`.

#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::TcpListener;

use aui_compiler::{
    AuiPageSpec, CompiledAuiBundle, UiElementSpec, compile_page, encode_grpc_frame,
    format_ag_ui_sse,
};
use aui_core::AuiPreset;
use aui_macros::{aui_view, aui_wgsl};
use aui_unified::unified_engines;
use aui_wgsl::validate_and_reflect_wgsl;

// Validated AT RUSTC COMPILE TIME by REAL `naga 30.0.2`!
const BUILTIN_WGSL: &str = aui_wgsl!(
    r#"
@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> @builtin(position) vec4<f32> {
    var verts = array<vec2<f32>, 3>(vec2<f32>(-1.0, -3.0), vec2<f32>(3.0, 1.0), vec2<f32>(-1.0, 1.0));
    return vec4<f32>(verts[vid], 0.0, 1.0);
}
@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(0.08, 0.10, 0.16, 1.0);
}
"#
);

fn default_demo_page() -> AuiPageSpec {
    // Validated AT RUSTC COMPILE TIME by `aui_view!` anti-slop macro!
    let heading = aui_view!(h1 {
        id: "hero-title",
        label: "AUI Zero-Copy Design Runtime"
    });
    let primary_btn = aui_view!(button {
        id: "cta-ship",
        label: "Compile and Deploy",
        variant: "primary"
    });
    AuiPageSpec {
        title: "AUI — Bun for UI & Agents Design".to_owned(),
        description:
            "Zero-copy Rust + Bun W3C SSR, Tailwind v4, Base UI, GPUI, and WebGPU WGSL runtime."
                .to_owned(),
        preset: AuiPreset::AstryxDark,
        lang: "en".to_owned(),
        origin_url: "http://127.0.0.1".to_owned(),
        custom_wgsl: None,
        root: UiElementSpec {
            id: "workspace-shell".to_owned(),
            kind: "surface".to_owned(),
            label: "Unified W3C + GPUI + WebGPU Surface".to_owned(),
            variant: "default".to_owned(),
            children: vec![heading, primary_btn],
        },
    }
}

fn write_http(
    stream: &mut std::net::TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn route_request(path: &str, bundle: &CompiledAuiBundle) -> (&'static str, &'static str, Vec<u8>) {
    match path {
        "/" | "/index.html" => (
            "200 OK",
            "text/html; charset=utf-8",
            bundle.html.as_bytes().to_vec(),
        ),
        "/aui.css" => (
            "200 OK",
            "text/css; charset=utf-8",
            bundle.css.as_bytes().to_vec(),
        ),
        "/aui-client.js" => (
            "200 OK",
            "application/javascript; charset=utf-8",
            bundle.client_js.as_bytes().to_vec(),
        ),
        "/aui.wgsl" => (
            "200 OK",
            "text/wgsl; charset=utf-8",
            bundle.wgsl.as_bytes().to_vec(),
        ),
        "/llms.txt" => (
            "200 OK",
            "text/plain; charset=utf-8",
            bundle.llms_txt.as_bytes().to_vec(),
        ),
        "/.well-known/agent.json" => (
            "200 OK",
            "application/json; charset=utf-8",
            bundle.agent_json.as_bytes().to_vec(),
        ),
        "/api/health" => (
            "200 OK",
            "application/json; charset=utf-8",
            serde_json::json!({
                "ok": true,
                "engine": "aui",
                "engines": unified_engines(),
                "wgslFingerprint": format!("0x{:x}", bundle.wgsl_reflection.fingerprint),
                "sceneBytes": bundle.scene_bytes.len(),
            })
            .to_string()
            .into_bytes(),
        ),
        "/graphql" => (
            "200 OK",
            "application/json; charset=utf-8",
            serde_json::json!({
                "data": {
                    "aui": {
                        "version": env!("CARGO_PKG_VERSION"),
                        "engines": unified_engines(),
                        "accesskitNodes": bundle.accesskit_node_count
                    }
                }
            })
            .to_string()
            .into_bytes(),
        ),
        "/grpc" => (
            "200 OK",
            "application/grpc",
            encode_grpc_frame(bundle.agent_json.as_bytes()),
        ),
        "/ag-ui/stream" => {
            let sse = format_ag_ui_sse(
                "STATE_SNAPSHOT",
                &serde_json::json!({
                    "sceneBytes": bundle.scene_bytes.len(),
                    "wgslFingerprint": format!("0x{:x}", bundle.wgsl_reflection.fingerprint),
                }),
            );
            (
                "200 OK",
                "text/event-stream; charset=utf-8",
                sse.into_bytes(),
            )
        }
        _ => (
            "404 Not Found",
            "application/json; charset=utf-8",
            br#"{"error":"not_found"}"#.to_vec(),
        ),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("doctor") => {
            let refl = validate_and_reflect_wgsl(BUILTIN_WGSL);
            let out = serde_json::json!({
                "binary": "aui",
                "version": env!("CARGO_PKG_VERSION"),
                "embeddedJsEngine": false,
                "engines": unified_engines(),
                "builtinWgslNagaOk": refl.is_ok(),
            });
            println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
        }
        Some("wgsl") => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: aui wgsl <file.wgsl>");
                std::process::exit(2);
            };
            let Ok(src) = std::fs::read_to_string(path) else {
                eprintln!("aui wgsl: failed to read `{path}`");
                std::process::exit(1);
            };
            match validate_and_reflect_wgsl(&src) {
                Ok(refl) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&refl).unwrap_or_default()
                    );
                }
                Err(err) => {
                    eprintln!("aui wgsl error: {err}");
                    std::process::exit(1);
                }
            }
        }
        Some("compile") => {
            let page = if let Some(path) = args.get(1) {
                let raw = std::fs::read_to_string(path).unwrap_or_else(|e| {
                    eprintln!("aui compile: cannot read `{path}`: {e}");
                    std::process::exit(1);
                });
                serde_json::from_str::<AuiPageSpec>(&raw).unwrap_or_else(|e| {
                    eprintln!("aui compile: invalid page JSON: {e}");
                    std::process::exit(1);
                })
            } else {
                default_demo_page()
            };
            match compile_page(&page) {
                Ok(bundle) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "ok": true,
                            "htmlBytes": bundle.html.len(),
                            "cssBytes": bundle.css.len(),
                            "jsBytes": bundle.client_js.len(),
                            "wgslFingerprint": format!("0x{:x}", bundle.wgsl_reflection.fingerprint),
                            "sceneBytes": bundle.scene_bytes.len(),
                            "accesskitNodes": bundle.accesskit_node_count,
                        }))
                        .unwrap_or_default()
                    );
                }
                Err(err) => {
                    eprintln!("aui compile error: {err}");
                    std::process::exit(1);
                }
            }
        }
        Some("serve") => {
            let addr = args.get(1).map(String::as_str).unwrap_or("127.0.0.1:0");
            let max_reqs: Option<usize> = args.get(2).and_then(|s| s.parse().ok());
            let bundle = compile_page(&default_demo_page()).unwrap_or_else(|e| {
                eprintln!("aui serve compile failed: {e}");
                std::process::exit(1);
            });
            let listener = TcpListener::bind(addr).unwrap_or_else(|e| {
                eprintln!("aui serve bind failed on {addr}: {e}");
                std::process::exit(1);
            });
            let bound = listener
                .local_addr()
                .map(|a| a.to_string())
                .unwrap_or_default();
            println!("{{\"listening\":\"http://{bound}\"}}");
            let mut served = 0usize;
            for incoming in listener.incoming().flatten() {
                let mut stream = incoming;
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req_line = std::str::from_utf8(&buf[..n])
                    .unwrap_or("")
                    .lines()
                    .next()
                    .unwrap_or("");
                let path = req_line.split_whitespace().nth(1).unwrap_or("/");
                let (status, ct, body) = route_request(path, &bundle);
                let _ = write_http(&mut stream, status, ct, &body);
                served += 1;
                if let Some(limit) = max_reqs
                    && served >= limit
                {
                    break;
                }
            }
        }
        Some("docs") => {
            let sub = args.get(1).map(String::as_str);
            if sub == Some("serve") {
                let Some(src) = args.get(2) else {
                    eprintln!("usage: aui docs serve <src_dir> [addr] [max_reqs]");
                    std::process::exit(2);
                };
                let addr = args.get(3).map(String::as_str).unwrap_or("127.0.0.1:4174");
                let max_reqs = args.get(4).and_then(|s| s.parse::<usize>().ok());
                let cfg = aui_compiler::docs::DocsSiteConfig {
                    origin_url: format!("http://{addr}"),
                    ..Default::default()
                };
                let site = aui_compiler::docs::compile_docs_dir(std::path::Path::new(src), cfg)
                    .unwrap_or_else(|e| {
                        eprintln!("aui docs serve error: {e}");
                        std::process::exit(1);
                    });
                let listener = TcpListener::bind(addr).unwrap_or_else(|e| {
                    eprintln!("aui docs serve: bind `{addr}` failed: {e}");
                    std::process::exit(1);
                });
                let mut served = 0usize;
                for stream in listener.incoming().flatten() {
                    let mut stream = stream;
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let path = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
                    let wants_md = req.lines().any(|l| {
                        let lo = l.to_ascii_lowercase();
                        lo.starts_with("accept:") && lo.contains("text/markdown")
                    });
                    let (status, ct, body) = route_docs_request(path, wants_md, &site);
                    let _ = write_http(&mut stream, status, ct, &body);
                    served += 1;
                    if let Some(limit) = max_reqs
                        && served >= limit
                    {
                        break;
                    }
                }
                return;
            }
            if sub != Some("build") {
                eprintln!("usage: aui docs <build <src> <out> | serve <src> [addr] [max_reqs]>");
                std::process::exit(2);
            }
            let (Some(src), Some(out)) = (args.get(2), args.get(3)) else {
                eprintln!("usage: aui docs build <src_dir> <out_dir> [--origin URL] [--title TITLE]");
                std::process::exit(2);
            };
            let mut cfg = aui_compiler::docs::DocsSiteConfig::default();
            let mut i = 4;
            while i + 1 < args.len() {
                match args[i].as_str() {
                    "--origin" => {
                        cfg.origin_url = args[i + 1].clone();
                        i += 2;
                    }
                    "--title" => {
                        cfg.site_title = args[i + 1].clone();
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
            let site = aui_compiler::docs::compile_docs_dir(std::path::Path::new(src), cfg)
                .unwrap_or_else(|e| {
                    eprintln!("aui docs build error: {e}");
                    std::process::exit(1);
                });
            aui_compiler::docs::write_docs_site(&site, std::path::Path::new(out)).unwrap_or_else(
                |e| {
                    eprintln!("aui docs write error: {e}");
                    std::process::exit(1);
                },
            );
            println!(
                "{}",
                serde_json::json!({
                    "ok": true,
                    "pages": site.pages.len(),
                    "outDir": out,
                    "artifacts": [
                        "index.html",
                        "aui-docs.css",
                        "aui-docs.js",
                        "llms.txt",
                        "llms-full.txt",
                        "sitemap.xml",
                        "robots.txt",
                        "feed.xml",
                        "search-index.json",
                        ".well-known/agent.json",
                        ".well-known/mcp.json"
                    ]
                })
            );
        }
        _ => {
            eprintln!(
                "usage: aui <doctor|wgsl <file>|compile [page.json]|serve [addr] [max_reqs]|docs build <src> <out>>"
            );
            std::process::exit(2);
        }
    }
}

fn route_docs_request(
    path: &str,
    wants_markdown: bool,
    site: &aui_compiler::docs::CompiledDocsSite,
) -> (&'static str, &'static str, Vec<u8>) {
    match path {
        "/aui-docs.css" => ("200 OK", "text/css; charset=utf-8", site.css.as_bytes().to_vec()),
        "/aui-docs.js" => ("200 OK", "application/javascript; charset=utf-8", site.client_js.as_bytes().to_vec()),
        "/llms.txt" => ("200 OK", "text/plain; charset=utf-8", site.llms_txt.as_bytes().to_vec()),
        "/llms-full.txt" => ("200 OK", "text/markdown; charset=utf-8", site.llms_full_txt.as_bytes().to_vec()),
        "/sitemap.xml" => ("200 OK", "application/xml; charset=utf-8", site.sitemap_xml.as_bytes().to_vec()),
        "/robots.txt" => ("200 OK", "text/plain; charset=utf-8", site.robots_txt.as_bytes().to_vec()),
        "/feed.xml" => ("200 OK", "application/atom+xml; charset=utf-8", site.feed_xml.as_bytes().to_vec()),
        "/search-index.json" => ("200 OK", "application/json; charset=utf-8", site.search_index_json.as_bytes().to_vec()),
        "/.well-known/agent.json" => ("200 OK", "application/json; charset=utf-8", site.agent_json.as_bytes().to_vec()),
        "/.well-known/mcp.json" => ("200 OK", "application/json; charset=utf-8", site.mcp_json.as_bytes().to_vec()),
        _ => {
            let trimmed = path.trim_start_matches('/');
            let (slug, force_md) = if trimmed.is_empty() || trimmed == "index.html" {
                ("index", false)
            } else if let Some(s) = trimmed.strip_suffix(".md") {
                (s, true)
            } else if let Some(s) = trimmed.strip_suffix(".html") {
                (s, false)
            } else {
                (trimmed, false)
            };
            if let Some(page) = site.pages.iter().find(|p| p.slug == slug) {
                if force_md || wants_markdown {
                    ("200 OK", "text/markdown; charset=utf-8", page.raw_markdown.as_bytes().to_vec())
                } else {
                    ("200 OK", "text/html; charset=utf-8", page.full_html.as_bytes().to_vec())
                }
            } else {
                ("404 Not Found", "application/json; charset=utf-8", br#"{"error":"not_found"}"#.to_vec())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_request_serves_all_w3c_and_multi_protocol_endpoints() {
        let bundle = compile_page(&default_demo_page()).expect("compile default page");
        for (path, expected_ct) in [
            ("/", "text/html"),
            ("/aui.css", "text/css"),
            ("/aui-client.js", "application/javascript"),
            ("/aui.wgsl", "text/wgsl"),
            ("/llms.txt", "text/plain"),
            ("/.well-known/agent.json", "application/json"),
            ("/api/health", "application/json"),
            ("/graphql", "application/json"),
            ("/grpc", "application/grpc"),
            ("/ag-ui/stream", "text/event-stream"),
        ] {
            let (status, ct, body) = route_request(path, &bundle);
            assert_eq!(status, "200 OK", "path {path}");
            assert!(ct.starts_with(expected_ct), "path {path}: {ct}");
            assert!(!body.is_empty(), "path {path}");
        }
    }
}
