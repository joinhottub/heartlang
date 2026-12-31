// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Heart `@certified` -> LeanRust (`leanrust-core-3`) extractor bridge.
//!
//! Scans `.heart` / `.blood` source files for pure integer/boolean functions
//! marked `@certified` (with optional `@requires("...")` / `@ensures("...")`
//! contracts), refuses forbidden `chrome://` leaks or ambient `needs`, and emits
//! a clean `#![no_std]` LeanRust `certified.rs` module ready for `hm-leanrust prove`
//! in Lean 4.35.0.

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractedCertifiedFunction {
    pub name: String,
    pub params: Vec<(String, String)>,
    pub return_type: String,
    pub requires: Vec<String>,
    pub ensures: Vec<String>,
    pub body_lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProveBridgeResult {
    pub functions: Vec<ExtractedCertifiedFunction>,
    pub emitted_leanrust_rs: String,
}

fn is_leanrust_scalar(ty: &str) -> bool {
    matches!(
        ty.trim(),
        "bool" | "u8" | "u16" | "u32" | "u64" | "i32" | "i64"
    )
}

fn strip_blood_int_suffixes(line: &str) -> String {
    // Heart/Blood uses `960u64` / `20u32` / `0u8`, which is also valid Rust syntax!
    line.to_string()
}

fn normalize_annotation_line(line: &str) -> &str {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("///") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("//") {
        rest.trim()
    } else {
        trimmed
    }
}

fn extract_quoted_arg(line: &str, prefix: &str) -> Option<String> {
    let rest = normalize_annotation_line(line).strip_prefix(prefix)?;
    let start = rest.find('"')? + 1;
    let end = rest[start..].rfind('"')? + start;
    Some(rest[start..end].to_string())
}

/// Parse `@certified` or `/// @certified` pure functions from Heart/Blood source and emit a LeanRust `certified.rs` file.
pub fn extract_certified_to_leanrust(source: &str) -> Result<ProveBridgeResult, String> {
    if source.to_ascii_lowercase().contains("chrome://") {
        return Err("Heart prove bridge refused source containing forbidden chrome:// scheme (use surf:// only).".into());
    }

    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0usize;
    let mut functions = Vec::new();

    while i < lines.len() {
        let trimmed = normalize_annotation_line(lines[i]);
        if trimmed == "@certified" {
            let mut requires = Vec::new();
            let mut ensures = Vec::new();
            i += 1;
            while i < lines.len() {
                let raw = lines[i].trim();
                let norm = normalize_annotation_line(raw);
                if let Some(r) = extract_quoted_arg(raw, "@requires") {
                    requires.push(r);
                    i += 1;
                } else if let Some(e) = extract_quoted_arg(raw, "@ensures") {
                    ensures.push(e);
                    i += 1;
                } else if norm.starts_with('@') || raw.is_empty() || raw.starts_with("//") {
                    i += 1;
                } else {
                    break;
                }
            }
            if i >= lines.len() {
                return Err("dangling @certified annotation at end of file".into());
            }
            let sig = lines[i].trim();
            if sig.contains("needs {") || sig.contains("needs{") {
                return Err(format!(
                    "@certified function `{sig}` cannot declare side-effect `needs` (keep Lean 4 kernels pure)"
                ));
            }
            let after_fn = sig
                .strip_prefix("pub fn ")
                .or_else(|| sig.strip_prefix("fn "))
                .or_else(|| sig.strip_prefix("priv fn "))
                .ok_or_else(|| format!("expected function declaration after @certified, got `{sig}`"))?;
            let lparen = after_fn
                .find('(')
                .ok_or_else(|| format!("missing `(` in `{sig}`"))?;
            let rparen = after_fn
                .find(')')
                .ok_or_else(|| format!("missing `)` in `{sig}`"))?;
            let name = after_fn[..lparen].trim().to_string();
            let params_raw = after_fn[lparen + 1..rparen].trim();
            let mut params = Vec::new();
            if !params_raw.is_empty() {
                for p in params_raw.split(',') {
                    let mut kv = p.splitn(2, ':');
                    let pname = kv
                        .next()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| format!("invalid param `{p}` in `{name}`"))?;
                    let pty = kv
                        .next()
                        .map(str::trim)
                        .filter(|s| is_leanrust_scalar(s))
                        .ok_or_else(|| {
                            format!(
                                "param `{pname}` in @certified `{name}` must use a leanrust-core-3 scalar (bool, u8..u64, i32..i64)"
                            )
                        })?;
                    params.push((pname.to_string(), pty.to_string()));
                }
            }
            let arrow = after_fn[rparen + 1..]
                .find("->")
                .ok_or_else(|| format!("missing return type `->` in `{sig}`"))?;
            let ret_slice = &after_fn[rparen + 1 + arrow + 2..];
            let ret_end = ret_slice.find('{').unwrap_or(ret_slice.len());
            let return_type = ret_slice[..ret_end].trim().to_string();
            if !is_leanrust_scalar(&return_type) {
                return Err(format!(
                    "return type `{return_type}` in @certified `{name}` must be a leanrust-core-3 scalar"
                ));
            }

            // Collect body lines until matching brace depth returns to 0.
            let mut depth: i32 = sig.matches('{').count() as i32 - sig.matches('}').count() as i32;
            let mut body_lines = Vec::new();
            if depth == 0 {
                // Single-line function: extract between `{` and `}`
                if let (Some(lb), Some(rb)) = (sig.find('{'), sig.rfind('}')) {
                    let inner = sig[lb + 1..rb].trim();
                    if !inner.is_empty() {
                        body_lines.push(format!("    {}", strip_blood_int_suffixes(inner)));
                    }
                }
                i += 1;
            } else {
                i += 1;
                while i < lines.len() && depth > 0 {
                    let ln = lines[i];
                    let opens = ln.matches('{').count() as i32;
                    let closes = ln.matches('}').count() as i32;
                    let next_depth = depth + opens - closes;
                    if next_depth > 0 {
                        body_lines.push(strip_blood_int_suffixes(ln));
                    } else if let Some(rb) = ln.rfind('}') {
                        let before = ln[..rb].trim();
                        if !before.is_empty() {
                            body_lines.push(format!("    {}", strip_blood_int_suffixes(before)));
                        }
                    }
                    depth = next_depth;
                    i += 1;
                }
            }

            if ensures.is_empty() {
                return Err(format!(
                    "@certified function `{name}` requires at least one @ensures(\"...\") specification"
                ));
            }

            functions.push(ExtractedCertifiedFunction {
                name,
                params,
                return_type,
                requires,
                ensures,
                body_lines,
            });
            continue;
        }
        i += 1;
    }

    if functions.is_empty() {
        return Err("no @certified functions found in Heart source".into());
    }

    let mut out = String::from(
        "// Auto-extracted by `heart prove` (`heart-core::prove_bridge`) for Lean 4.35.0 (`leanrust-core-3`).\n\
         use leanrust::{ensures, input, noninterference, requires, trusted, unhackable};\n\n",
    );
    for f in &functions {
        out.push_str("#[unhackable]\n#[noninterference]\n#[trusted]\n");
        for r in &f.requires {
            out.push_str(&format!("#[requires(\"{r}\")]\n"));
        }
        for e in &f.ensures {
            out.push_str(&format!("#[ensures(\"{e}\")]\n"));
        }
        for (pname, _) in &f.params {
            out.push_str(&format!("#[input({pname}, trusted)]\n"));
        }
        let plist = f
            .params
            .iter()
            .map(|(n, t)| format!("{n}: {t}"))
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "pub fn {}({}) -> {} {{\n",
            f.name, plist, f.return_type
        ));
        for bl in &f.body_lines {
            out.push_str(bl);
            out.push('\n');
        }
        out.push_str("}\n\n");
    }

    Ok(ProveBridgeResult {
        functions,
        emitted_leanrust_rs: out,
    })
}
