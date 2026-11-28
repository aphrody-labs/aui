//! Compile-time Anti-Slop procedural macros for `aui`.
//!
//! - `aui_wgsl!("...")`: runs REAL `naga 30.0.2` parsing & full validation AT RUSTC COMPILE TIME!
//!   Invalid WGSL or legacy WebGL/GLSL fails `cargo build` with a real Naga diagnostic!
//! - `aui_view! { ... }`: enforces semantic landmarks, rejects hardcoded `#hex` colors,
//!   banned AI-slop copy (`Lorem ipsum`, `TODO`, `TBD`, `placeholder`), and unlabelled
//!   interactive controls AT RUSTC COMPILE TIME!

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Ident, LitStr, Token, braced, parse_macro_input};

const BANNED_SLOP_PHRASES: &[&str] = &[
    "lorem ipsum",
    "todo",
    "tbd",
    "placeholder",
    "coming soon",
    "insert text here",
    "click here",
];

fn contains_hardcoded_hex(text: &str) -> bool {
    let bytes = text.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'#' {
            let rem = &bytes[i + 1..];
            let hex_len = rem.iter().take_while(|b| b.is_ascii_hexdigit()).count();
            if matches!(hex_len, 3 | 4 | 6 | 8) {
                return true;
            }
        }
    }
    false
}

/// Validate a WGSL shader string AT COMPILE TIME using real `naga 30.0.2`.
///
/// Expands to a `&'static str` containing the validated WGSL source, or emits `compile_error!`
/// with the exact Naga parser/validator diagnostic.
#[proc_macro]
pub fn aui_wgsl(input: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(input as LitStr);
    let src = lit.value();
    match aui_wgsl::validate_and_reflect_wgsl(&src) {
        Ok(_) => quote!(#lit).into(),
        Err(err) => {
            let msg = format!("[aui_wgsl! compile-time Naga error] {err}");
            syn::Error::new(lit.span(), msg).to_compile_error().into()
        }
    }
}

struct AuiAttr {
    key: Ident,
    val: LitStr,
}

impl Parse for AuiAttr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let key: Ident = input.parse()?;
        input.parse::<Token![:]>()?;
        let val: LitStr = input.parse()?;
        Ok(Self { key, val })
    }
}

struct AuiViewNode {
    tag: Ident,
    attrs: Punctuated<AuiAttr, Token![,]>,
}

impl Parse for AuiViewNode {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let tag: Ident = input.parse()?;
        let content;
        braced!(content in input);
        let attrs = content.parse_terminated(AuiAttr::parse, Token![,])?;
        Ok(Self { tag, attrs })
    }
}

/// Compile-time anti-slop UI element macro producing `aui_compiler::UiElementSpec`.
///
/// Enforces at `rustc` compile time:
/// - No hardcoded `#RGB` / `#RRGGBB` hex colors in attributes (must use design tokens)
/// - No banned slop copy (`Lorem ipsum`, `TODO`, `TBD`, `placeholder`, `click here`)
/// - Interactive elements (`button`, `input`, `link`) MUST declare a non-empty `label`
/// - Rejects clickable `div` (`div` with `on_click`) — forces semantic `button` / `link`
#[proc_macro]
pub fn aui_view(input: TokenStream) -> TokenStream {
    let node = parse_macro_input!(input as AuiViewNode);
    let tag_str = node.tag.to_string();

    let mut id_lit: Option<LitStr> = None;
    let mut label_lit: Option<LitStr> = None;
    let mut variant_lit: Option<LitStr> = None;
    let mut has_on_click = false;

    for attr in &node.attrs {
        let key = attr.key.to_string();
        let val = attr.val.value();
        let lower = val.to_ascii_lowercase();

        if contains_hardcoded_hex(&val) {
            return syn::Error::new(
                attr.val.span(),
                format!(
                    "[aui anti-slop] hardcoded hex color `{val}` forbidden in `{key}`; use semantic AUI design tokens (canvas, surface, primary, muted, border)"
                ),
            )
            .to_compile_error()
            .into();
        }
        for slop in BANNED_SLOP_PHRASES {
            if lower.contains(slop) {
                return syn::Error::new(
                    attr.val.span(),
                    format!(
                        "[aui anti-slop] banned placeholder/slop text `{slop}` rejected at compile time"
                    ),
                )
                .to_compile_error()
                .into();
            }
        }
        match key.as_str() {
            "id" => id_lit = Some(attr.val.clone()),
            "label" => label_lit = Some(attr.val.clone()),
            "variant" => variant_lit = Some(attr.val.clone()),
            "on_click" => has_on_click = true,
            _ => {}
        }
    }

    if tag_str == "div" && has_on_click {
        return syn::Error::new(
            node.tag.span(),
            "[aui anti-slop] clickable `div` is forbidden for W3C accessibility; use semantic `button` or `link`",
        )
        .to_compile_error()
        .into();
    }

    if matches!(tag_str.as_str(), "button" | "input" | "link") {
        let missing_label = label_lit
            .as_ref()
            .is_none_or(|l| l.value().trim().is_empty());
        if missing_label {
            return syn::Error::new(
                node.tag.span(),
                format!(
                    "[aui anti-slop] interactive `{tag_str}` must declare a non-empty accessible `label`"
                ),
            )
            .to_compile_error()
            .into();
        }
    }

    let id_expr = id_lit
        .map(|l| quote!(#l.to_owned()))
        .unwrap_or_else(|| quote!(#tag_str.to_owned()));
    let label_expr = label_lit
        .map(|l| quote!(#l.to_owned()))
        .unwrap_or_else(|| quote!(String::new()));
    let variant_expr = variant_lit
        .map(|l| quote!(#l.to_owned()))
        .unwrap_or_else(|| quote!("default".to_owned()));

    quote! {
        ::aui_compiler::UiElementSpec {
            id: #id_expr,
            kind: #tag_str.to_owned(),
            label: #label_expr,
            variant: #variant_expr,
            children: Vec::new(),
        }
    }
    .into()
}
