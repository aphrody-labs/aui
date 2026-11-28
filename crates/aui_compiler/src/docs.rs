//! Pure-Rust AI-First, SEO-Complete, Web-Ready Docs Generator (`#![forbid(unsafe_code)]`).
//!
//! Compiles a directory of Markdown/MDX files with YAML frontmatter into:
//! - Semantic HTML5 3-column responsive docs UI (`<header>`, `<nav>`, `<main><article>`, `<aside>`, `<footer>`)
//! - OKLCH `light-dark(...)` theme tokens + `⌘K` instant search + Copy Markdown / Copy Code client JS
//! - Full SEO: canonical URL, `hreflang`, Open Graph, Twitter Card, `TechArticle` + `BreadcrumbList` + `WebSite` JSON-LD, `/sitemap.xml`, `/robots.txt`, `/feed.xml`
//! - Full AI-First: `/llms.txt`, `/llms-full.txt`, per-page `/<slug>.md` mirrors, `/.well-known/agent.json`, `/.well-known/mcp.json`, `/search-index.json`

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DocsBuildError {
    #[error("docs I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("docs directory `{0}` contains no .md or .mdx files")]
    EmptyDocsDir(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocsSiteConfig {
    pub site_title: String,
    pub site_description: String,
    pub origin_url: String,
    pub default_lang: String,
}

impl Default for DocsSiteConfig {
    fn default() -> Self {
        Self {
            site_title: "AUI Docs".to_owned(),
            site_description: "Zero-copy Rust + Bun UI, Design, and AI-First Web Documentation."
                .to_owned(),
            origin_url: "https://docs.aui.dev".to_owned(),
            default_lang: "en".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocHeading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledDocPage {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub section: String,
    pub order: i32,
    pub lang: String,
    pub raw_markdown: String,
    pub html_body: String,
    pub full_html: String,
    pub headings: Vec<DocHeading>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledDocsSite {
    pub config: DocsSiteConfig,
    pub pages: Vec<CompiledDocPage>,
    pub css: String,
    pub client_js: String,
    pub llms_txt: String,
    pub llms_full_txt: String,
    pub sitemap_xml: String,
    pub robots_txt: String,
    pub feed_xml: String,
    pub search_index_json: String,
    pub agent_json: String,
    pub mcp_json: String,
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn slugify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_dash = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}

struct Frontmatter {
    title: String,
    description: String,
    section: String,
    order: i32,
    lang: String,
    body: String,
}

fn parse_frontmatter(raw: &str, fallback_slug: &str, default_lang: &str) -> Frontmatter {
    let mut title = fallback_slug.replace('-', " ");
    let mut description = format!("Documentation for {title}.");
    let mut section = "Guide".to_owned();
    let mut order = 100;
    let mut lang = default_lang.to_owned();
    let mut body = raw.to_owned();

    if let Some(rest) = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n"))
        && let Some(end) = rest.find("\n---")
    {
        let fm = &rest[..end];
        let after = &rest[end + 4..];
        body = after.trim_start_matches(['\r', '\n']).to_owned();
        for line in fm.lines() {
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim();
                let val = v.trim().trim_matches('"').trim_matches('\'');
                match key {
                    "title" if !val.is_empty() => title = val.to_owned(),
                    "description" if !val.is_empty() => description = val.to_owned(),
                    "section" if !val.is_empty() => section = val.to_owned(),
                    "order" => {
                        if let Ok(n) = val.parse::<i32>() {
                            order = n;
                        }
                    }
                    "lang" if !val.is_empty() => lang = val.to_owned(),
                    _ => {}
                }
            }
        }
    }

    Frontmatter {
        title,
        description,
        section,
        order,
        lang,
        body,
    }
}

fn render_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '`'
            && let Some(end) = chars[i + 1..].iter().position(|&c| c == '`')
        {
            let code: String = chars[i + 1..i + 1 + end].iter().collect();
            out.push_str("<code>");
            out.push_str(&escape_html(&code));
            out.push_str("</code>");
            i += end + 2;
            continue;
        }
        if i + 1 < chars.len()
            && chars[i] == '*'
            && chars[i + 1] == '*'
            && let Some(end) = chars[i + 2..]
                .windows(2)
                .position(|w| w[0] == '*' && w[1] == '*')
        {
            let strong: String = chars[i + 2..i + 2 + end].iter().collect();
            out.push_str("<strong>");
            out.push_str(&escape_html(&strong));
            out.push_str("</strong>");
            i += end + 4;
            continue;
        }
        if chars[i] == '['
            && let Some(mid) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let after_mid = i + 1 + mid + 1;
            if after_mid < chars.len()
                && chars[after_mid] == '('
                && let Some(end) = chars[after_mid + 1..].iter().position(|&c| c == ')')
            {
                let label: String = chars[i + 1..i + 1 + mid].iter().collect();
                let href: String = chars[after_mid + 1..after_mid + 1 + end].iter().collect();
                out.push_str(&format!(
                    "<a href=\"{}\">{}</a>",
                    escape_html(&href),
                    escape_html(&label)
                ));
                i = after_mid + 1 + end + 1;
                continue;
            }
        }
        let c = chars[i];
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

fn render_markdown(md: &str) -> (String, Vec<DocHeading>) {
    let mut html = String::with_capacity(md.len() * 2);
    let mut headings = Vec::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut in_list = false;

    for line in md.lines() {
        let trimmed = line.trim_end();
        if let Some(fence) = trimmed.strip_prefix("```") {
            if in_code {
                html.push_str(&format!(
                    "<div class=\"code-block\"><div class=\"code-bar\"><span>{}</span><button type=\"button\" data-copy-code>Copy</button></div><pre><code class=\"language-{}\">{}</code></pre></div>\n",
                    escape_html(&code_lang),
                    escape_html(&code_lang),
                    escape_html(&code_buf)
                ));
                code_buf.clear();
                code_lang.clear();
                in_code = false;
            } else {
                if in_list {
                    html.push_str("</ul>\n");
                    in_list = false;
                }
                in_code = true;
                code_lang = fence.trim().to_owned();
                if code_lang.is_empty() {
                    code_lang = "text".to_owned();
                }
            }
            continue;
        }
        if in_code {
            code_buf.push_str(line);
            code_buf.push('\n');
            continue;
        }
        if trimmed.is_empty() {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            let id = slugify(rest);
            headings.push(DocHeading {
                level: 3,
                id: id.clone(),
                text: rest.to_owned(),
            });
            html.push_str(&format!("<h3 id=\"{id}\">{}</h3>\n", render_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            let id = slugify(rest);
            headings.push(DocHeading {
                level: 2,
                id: id.clone(),
                text: rest.to_owned(),
            });
            html.push_str(&format!("<h2 id=\"{id}\">{}</h2>\n", render_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            let id = slugify(rest);
            headings.push(DocHeading {
                level: 1,
                id: id.clone(),
                text: rest.to_owned(),
            });
            html.push_str(&format!("<h1 id=\"{id}\">{}</h1>\n", render_inline(rest)));
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            if !in_list {
                html.push_str("<ul>\n");
                in_list = true;
            }
            html.push_str(&format!("<li>{}</li>\n", render_inline(rest)));
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            html.push_str(&format!(
                "<blockquote><p>{}</p></blockquote>\n",
                render_inline(rest)
            ));
        } else {
            if in_list {
                html.push_str("</ul>\n");
                in_list = false;
            }
            html.push_str(&format!("<p>{}</p>\n", render_inline(trimmed)));
        }
    }
    if in_list {
        html.push_str("</ul>\n");
    }
    (html, headings)
}

fn docs_css() -> String {
    r#":root {
  color-scheme: light dark;
  --bg: light-dark(oklch(0.99 0.002 250), oklch(0.14 0.015 255));
  --surface: light-dark(oklch(0.96 0.004 250), oklch(0.18 0.018 255));
  --fg: light-dark(oklch(0.18 0.015 255), oklch(0.95 0.006 250));
  --muted: light-dark(oklch(0.45 0.015 255), oklch(0.72 0.012 250));
  --accent: light-dark(oklch(0.52 0.19 258), oklch(0.72 0.16 258));
  --border: light-dark(oklch(0.88 0.008 250), oklch(0.28 0.02 255));
  --radius: 10px;
}
* { box-sizing: border-box; }
body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--fg); line-height: 1.65; }
.topbar { position: sticky; top: 0; z-index: 20; display: flex; align-items: center; justify-content: space-between; gap: 1rem; padding: 0.75rem 1.5rem; background: var(--surface); border-bottom: 1px solid var(--border); }
.topbar a { color: var(--fg); text-decoration: none; font-weight: 700; }
.topbar-actions { display: flex; gap: 0.5rem; align-items: center; }
.topbar button, .topbar input { font: inherit; padding: 0.35rem 0.7rem; border-radius: var(--radius); border: 1px solid var(--border); background: var(--bg); color: var(--fg); }
.layout { display: grid; grid-template-columns: 240px minmax(0, 1fr) 220px; gap: 2rem; max-width: 1400px; margin: 0 auto; padding: 1.5rem; }
.sidebar h2, .toc h2 { font-size: 0.78rem; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); margin: 1rem 0 0.4rem; }
.sidebar ul, .toc ul { list-style: none; padding: 0; margin: 0; }
.sidebar a, .toc a { display: block; padding: 0.25rem 0.5rem; border-radius: 6px; color: var(--fg); text-decoration: none; font-size: 0.92rem; }
.sidebar a[aria-current="page"], .sidebar a:hover, .toc a:hover { background: var(--surface); color: var(--accent); }
article { min-width: 0; }
article h1 { font-size: 2rem; line-height: 1.2; margin-top: 0; }
article h2 { margin-top: 2rem; border-bottom: 1px solid var(--border); padding-bottom: 0.3rem; }
article code { font-family: ui-monospace, SFMono-Regular, monospace; background: var(--surface); padding: 0.1rem 0.35rem; border-radius: 4px; font-size: 0.9em; }
.code-block { margin: 1rem 0; border: 1px solid var(--border); border-radius: var(--radius); overflow: hidden; background: var(--surface); }
.code-bar { display: flex; justify-content: space-between; align-items: center; padding: 0.35rem 0.75rem; font-size: 0.8rem; color: var(--muted); border-bottom: 1px solid var(--border); }
.code-block pre { margin: 0; padding: 0.85rem; overflow-x: auto; }
.code-block pre code { background: transparent; padding: 0; }
.pager { display: flex; justify-content: space-between; margin-top: 2.5rem; padding-top: 1rem; border-top: 1px solid var(--border); }
footer { max-width: 1400px; margin: 2rem auto 0; padding: 1.5rem; border-top: 1px solid var(--border); color: var(--muted); font-size: 0.88rem; display: flex; justify-content: space-between; flex-wrap: wrap; gap: 1rem; }
@media (max-width: 1024px) { .layout { grid-template-columns: 1fr; } .toc { display: none; } }
"#
    .to_owned()
}

fn docs_client_js() -> String {
    r#"const searchInput = document.querySelector("[data-docs-search]");
const resultsBox = document.querySelector("[data-search-results]");
let searchIndex = null;
async function loadIndex() {
  if (!searchIndex) {
    const res = await fetch("/search-index.json");
    searchIndex = await res.json();
  }
  return searchIndex;
}
window.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    searchInput?.focus();
  }
});
searchInput?.addEventListener("input", async (e) => {
  const q = e.target.value.trim().toLowerCase();
  if (!resultsBox) return;
  if (!q) { resultsBox.innerHTML = ""; return; }
  const idx = await loadIndex();
  const hits = idx.filter((p) => (p.title + " " + p.description + " " + p.text).toLowerCase().includes(q)).slice(0, 6);
  resultsBox.innerHTML = hits.map((h) => `<a href="${h.url}">${h.title}</a>`).join("");
});
document.querySelectorAll("[data-copy-code]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const code = btn.closest(".code-block")?.querySelector("code")?.textContent ?? "";
    navigator.clipboard?.writeText(code);
    btn.textContent = "Copied";
    setTimeout(() => { btn.textContent = "Copy"; }, 1200);
  });
});
document.querySelector("[data-copy-md]")?.addEventListener("click", async (e) => {
  const mdUrl = e.currentTarget.getAttribute("data-copy-md");
  if (!mdUrl) return;
  const txt = await (await fetch(mdUrl)).text();
  await navigator.clipboard?.writeText(txt);
  e.currentTarget.textContent = "Markdown Copied";
});
"#
    .to_owned()
}

fn page_href(slug: &str) -> String {
    if slug == "index" {
        "/".to_owned()
    } else {
        format!("/{slug}.html")
    }
}

fn page_md_href(slug: &str) -> String {
    format!("/{slug}.md")
}

/// Compile a directory of `.md` / `.mdx` files into a complete AI-first, SEO-ready docs site.
pub fn compile_docs_dir(
    src_dir: &Path,
    config: DocsSiteConfig,
) -> Result<CompiledDocsSite, DocsBuildError> {
    let mut raw_pages = Vec::new();
    for entry in fs::read_dir(src_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "md" && ext != "mdx" {
            continue;
        }
        let slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("page")
            .to_owned();
        let raw_markdown = fs::read_to_string(&path)?;
        let fm = parse_frontmatter(&raw_markdown, &slug, &config.default_lang);
        let (html_body, headings) = render_markdown(&fm.body);
        raw_pages.push(CompiledDocPage {
            slug,
            title: fm.title,
            description: fm.description,
            section: fm.section,
            order: fm.order,
            lang: fm.lang,
            raw_markdown,
            html_body,
            full_html: String::new(),
            headings,
        });
    }

    if raw_pages.is_empty() {
        return Err(DocsBuildError::EmptyDocsDir(src_dir.display().to_string()));
    }

    raw_pages.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.slug.cmp(&b.slug)));

    // Group sidebar navigation by section
    let mut by_section: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for p in &raw_pages {
        by_section
            .entry(p.section.clone())
            .or_default()
            .push((p.slug.clone(), p.title.clone()));
    }

    let origin = config.origin_url.trim_end_matches('/');
    let mut pages = Vec::with_capacity(raw_pages.len());

    for (idx, mut p) in raw_pages.into_iter().enumerate() {
        let canonical = format!("{origin}{}", page_href(&p.slug));
        let md_href = page_md_href(&p.slug);

        let mut sidebar = String::new();
        for (sec, items) in &by_section {
            sidebar.push_str(&format!("<h2>{}</h2><ul>", escape_html(sec)));
            for (slug, title) in items {
                let current = if slug == &p.slug {
                    " aria-current=\"page\""
                } else {
                    ""
                };
                sidebar.push_str(&format!(
                    "<li><a href=\"{}\"{current}>{}</a></li>",
                    page_href(slug),
                    escape_html(title)
                ));
            }
            sidebar.push_str("</ul>");
        }

        let mut toc = String::from("<h2>On this page</h2><ul>");
        for h in &p.headings {
            if h.level >= 2 {
                toc.push_str(&format!(
                    "<li><a href=\"#{}\">{}</a></li>",
                    escape_html(&h.id),
                    escape_html(&h.text)
                ));
            }
        }
        toc.push_str("</ul>");

        let json_ld = serde_json::json!({
            "@context": "https://schema.org",
            "@graph": [
                {
                    "@type": "TechArticle",
                    "headline": p.title,
                    "description": p.description,
                    "url": canonical,
                    "inLanguage": p.lang
                },
                {
                    "@type": "BreadcrumbList",
                    "itemListElement": [
                        { "@type": "ListItem", "position": 1, "name": config.site_title, "item": format!("{origin}/") },
                        { "@type": "ListItem", "position": 2, "name": p.title, "item": canonical }
                    ]
                },
                {
                    "@type": "WebSite",
                    "name": config.site_title,
                    "url": format!("{origin}/"),
                    "potentialAction": {
                        "@type": "SearchAction",
                        "target": format!("{origin}/?q={{search_term_string}}"),
                        "query-input": "required name=search_term_string"
                    }
                }
            ]
        });

        p.full_html = format!(
            r#"<!DOCTYPE html>
<html lang="{lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title} — {site_title}</title>
  <meta name="description" content="{desc}">
  <link rel="canonical" href="{canonical}">
  <link rel="alternate" hreflang="en" href="{canonical}">
  <link rel="alternate" hreflang="fr" href="{canonical}">
  <link rel="alternate" type="text/markdown" href="{md_href}">
  <link rel="alternate" type="application/atom+xml" href="/feed.xml" title="{site_title}">
  <meta property="og:type" content="article">
  <meta property="og:title" content="{title}">
  <meta property="og:description" content="{desc}">
  <meta property="og:url" content="{canonical}">
  <meta name="twitter:card" content="summary_large_image">
  <link rel="stylesheet" href="/aui-docs.css">
  <script type="application/ld+json">{json_ld}</script>
</head>
<body>
  <header class="topbar">
    <a href="/">{site_title}</a>
    <div class="topbar-actions">
      <input type="search" placeholder="Search docs (⌘K)" aria-label="Search docs" data-docs-search>
      <button type="button" data-copy-md="{md_href}">Copy Markdown</button>
      <a href="/llms.txt">llms.txt</a>
    </div>
  </header>
  <div data-search-results></div>
  <div class="layout">
    <nav class="sidebar" aria-label="Documentation">{sidebar}</nav>
    <main>
      <article data-page-index="{idx}">
        {body}
      </article>
    </main>
    <aside class="toc" aria-label="On this page">{toc}</aside>
  </div>
  <footer>
    <span>{site_title} · Zero-Copy AI-First Docs</span>
    <span><a href="/llms.txt">llms.txt</a> · <a href="/llms-full.txt">llms-full.txt</a> · <a href="/sitemap.xml">sitemap.xml</a> · <a href="/.well-known/mcp.json">mcp.json</a></span>
  </footer>
  <script type="module" src="/aui-docs.js"></script>
</body>
</html>
"#,
            lang = escape_html(&p.lang),
            title = escape_html(&p.title),
            site_title = escape_html(&config.site_title),
            desc = escape_html(&p.description),
            canonical = escape_html(&canonical),
            md_href = escape_html(&md_href),
            json_ld = json_ld,
            sidebar = sidebar,
            idx = idx,
            body = p.html_body,
            toc = toc,
        );

        pages.push(p);
    }

    // AI-First: /llms.txt & /llms-full.txt
    let mut llms_txt = format!(
        "# {}\n\n> {}\n\n## Documentation\n\n",
        config.site_title, config.site_description
    );
    let mut llms_full_txt = format!("# {} — Full Corpus\n\n", config.site_title);
    let mut sitemap_urls = String::new();
    let mut feed_entries = String::new();
    let mut search_items = Vec::with_capacity(pages.len());

    for p in &pages {
        let url = format!("{origin}{}", page_href(&p.slug));
        let md_url = format!("{origin}{}", page_md_href(&p.slug));
        llms_txt.push_str(&format!("- [{}]({}): {}\n", p.title, md_url, p.description));
        llms_full_txt.push_str(&format!("---\nurl: {md_url}\ntitle: {}\n---\n\n{}\n\n", p.title, p.raw_markdown));
        sitemap_urls.push_str(&format!("  <url><loc>{}</loc></url>\n", escape_html(&url)));
        feed_entries.push_str(&format!(
            "  <entry><title>{}</title><id>{}</id><link href=\"{}\"/><summary>{}</summary></entry>\n",
            escape_html(&p.title),
            escape_html(&url),
            escape_html(&url),
            escape_html(&p.description),
        ));
        search_items.push(serde_json::json!({
            "slug": p.slug,
            "title": p.title,
            "description": p.description,
            "section": p.section,
            "url": page_href(&p.slug),
            "mdUrl": page_md_href(&p.slug),
            "text": p.raw_markdown.chars().take(600).collect::<String>(),
        }));
    }

    let sitemap_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{sitemap_urls}</urlset>\n"
    );
    let robots_txt = format!("User-agent: *\nAllow: /\n\nSitemap: {origin}/sitemap.xml\nLLMs: {origin}/llms.txt\n");
    let feed_xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n  <title>{}</title>\n  <id>{origin}/</id>\n  <link href=\"{origin}/feed.xml\" rel=\"self\"/>\n{feed_entries}</feed>\n",
        escape_html(&config.site_title)
    );
    let search_index_json = serde_json::to_string_pretty(&search_items).unwrap_or_else(|_| "[]".to_owned());
    let agent_json = serde_json::json!({
        "name": config.site_title,
        "description": config.site_description,
        "url": origin,
        "llmsTxt": format!("{origin}/llms.txt"),
        "llmsFullTxt": format!("{origin}/llms-full.txt"),
        "searchIndex": format!("{origin}/search-index.json"),
        "markdownNegotiation": true,
        "pages": pages.len(),
    })
    .to_string();
    let mcp_json = serde_json::json!({
        "protocolVersion": "2026-07-28",
        "server": config.site_title,
        "resources": [
            { "uri": format!("{origin}/llms.txt"), "mimeType": "text/plain" },
            { "uri": format!("{origin}/llms-full.txt"), "mimeType": "text/markdown" },
            { "uri": format!("{origin}/search-index.json"), "mimeType": "application/json" }
        ]
    })
    .to_string();

    Ok(CompiledDocsSite {
        config,
        pages,
        css: docs_css(),
        client_js: docs_client_js(),
        llms_txt,
        llms_full_txt,
        sitemap_xml,
        robots_txt,
        feed_xml,
        search_index_json,
        agent_json,
        mcp_json,
    })
}

/// Write a compiled docs site to `out_dir` ready for static hosting / Cloudflare Pages / R2.
pub fn write_docs_site(site: &CompiledDocsSite, out_dir: &Path) -> Result<(), DocsBuildError> {
    fs::create_dir_all(out_dir)?;
    fs::create_dir_all(out_dir.join(".well-known"))?;
    fs::write(out_dir.join("aui-docs.css"), &site.css)?;
    fs::write(out_dir.join("aui-docs.js"), &site.client_js)?;
    fs::write(out_dir.join("llms.txt"), &site.llms_txt)?;
    fs::write(out_dir.join("llms-full.txt"), &site.llms_full_txt)?;
    fs::write(out_dir.join("sitemap.xml"), &site.sitemap_xml)?;
    fs::write(out_dir.join("robots.txt"), &site.robots_txt)?;
    fs::write(out_dir.join("feed.xml"), &site.feed_xml)?;
    fs::write(out_dir.join("search-index.json"), &site.search_index_json)?;
    fs::write(out_dir.join(".well-known/agent.json"), &site.agent_json)?;
    fs::write(out_dir.join(".well-known/mcp.json"), &site.mcp_json)?;

    for p in &site.pages {
        let html_name = if p.slug == "index" {
            "index.html".to_owned()
        } else {
            format!("{}.html", p.slug)
        };
        fs::write(out_dir.join(html_name), &p.full_html)?;
        fs::write(out_dir.join(format!("{}.md", p.slug)), &p.raw_markdown)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_markdown_to_seo_and_ai_first_bundle() {
        let dir = std::env::temp_dir().join("aui-docs-unit-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        fs::write(
            dir.join("index.md"),
            "---\ntitle: Home\ndescription: Zero-copy docs home\nsection: Start\norder: 1\n---\n\n# Welcome\n\n## Architecture\n\nBuilt with `aui`.\n",
        )
        .expect("write");

        let site = compile_docs_dir(&dir, DocsSiteConfig::default()).expect("compile");
        assert_eq!(site.pages.len(), 1);
        assert!(site.pages[0].full_html.contains("application/ld+json"));
        assert!(site.pages[0].full_html.contains("TechArticle"));
        assert!(site.pages[0].full_html.contains("rel=\"alternate\" type=\"text/markdown\""));
        assert!(site.llms_txt.contains("Home"));
        assert!(site.sitemap_xml.contains("<urlset"));
        assert!(site.mcp_json.contains("2026-07-28"));

        let _ = fs::remove_dir_all(&dir);
    }
}
