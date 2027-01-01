// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Zero-dependency (`#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`) Wasm binary
//! static I/O slab injector & unreachable-allocator export trimmer for **Heart**.
//!
//! Eliminates the per-fresh-Store `blood_alloc` roundtrip (~171 Wasmtime fuel/tick)
//! and allows `wasm-opt -Oz` to dead-code-eliminate the unused freestanding allocator
//! on `@budget(max_heap_allocs: 0)` Heart cartridges—without touching upstream Blood
//! compiler sources and with zero guest `unsafe` code.
//!
//! Every injected slab offset and memory ceiling is mechanically gated by Lean 4.35.0
//! `heart_verified::admit_heart_wasm_io_slab`.

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use heart_verified::{
    admit_heart_wasm_io_slab, HEART_MAX_IO_SLAB_BYTES, HEART_MAX_MEMORY_PAGES,
    HEART_MIN_IO_SLAB_BYTES,
};
use hottub_blood_core::{audit_blood_wasm, BloodBridgePolicy, BloodWasmAuditReport, Diagnostic};
use hottub_wasm_vm::{load_module, ValType, WasmVal};

/// Configuration for Heart's Lean 4–gated static Wasm I/O slab & allocator trimming pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartWasmSlabOptions {
    /// Sealed linear memory page ceiling (`1..=64`, default `32`).
    pub max_pages: u32,
    /// Optional static I/O slab size in bytes (`96..=131072`). When `Some`, injects a
    /// 2-instruction `(func (result i32) (i32.const <slab_offset>))` exported as `io_export_name`.
    pub io_slab_bytes: Option<u32>,
    /// Export name for the injected static I/O slab pointer (default `"robot_skill_io_ptr"`).
    pub io_export_name: String,
    /// Optional export name for the injected static I/O slab byte capacity
    /// (e.g. `Some("hottub_http_io_cap")`).
    pub io_cap_export_name: Option<String>,
    /// When `true`, injects a Lean 4–verified Wasm 1.0 MVP bump allocator exported as
    /// `reserve(len: i32) -> i32` over `[slab_offset, slab_offset + slab_bytes)` for
    /// Harmonic `surf://pods` (`hottub-wasm-core::point::RESERVE_SIGNATURE`) instead of
    /// `() -> i32` slab pointer exports.
    pub inject_pod_reserve: bool,
    /// When `true`, verifies via static call-graph BFS that `blood_alloc` is unreachable
    /// from all public exports, then trims internal Blood runtime/anchor exports
    /// (`blood_alloc`, `blood_free`, `__blood_last_trap_ptr`, `__wasm_call_ctors`, `*_root`).
    pub trim_unused_alloc: bool,
}

impl HeartWasmSlabOptions {
    pub fn robot_skill_default(max_pages: u32) -> Self {
        Self {
            max_pages: max_pages.clamp(2, HEART_MAX_MEMORY_PAGES),
            io_slab_bytes: Some(128),
            io_export_name: String::from("robot_skill_io_ptr"),
            io_cap_export_name: None,
            inject_pod_reserve: false,
            trim_unused_alloc: true,
        }
    }

    pub fn http_ssr_default(max_pages: u32) -> Self {
        Self {
            max_pages: max_pages.clamp(4, HEART_MAX_MEMORY_PAGES),
            io_slab_bytes: Some(131_072),
            io_export_name: String::from("hottub_http_io_ptr"),
            io_cap_export_name: Some(String::from("hottub_http_io_cap")),
            inject_pod_reserve: false,
            trim_unused_alloc: true,
        }
    }

    pub fn harmonic_pod_default(max_pages: u32) -> Self {
        Self {
            max_pages: max_pages.clamp(3, HEART_MAX_MEMORY_PAGES),
            io_slab_bytes: Some(65_536),
            io_export_name: String::from("reserve"),
            io_cap_export_name: None,
            inject_pod_reserve: true,
            trim_unused_alloc: true,
        }
    }

    pub fn trim_only(max_pages: u32) -> Self {
        Self {
            max_pages: max_pages.clamp(1, HEART_MAX_MEMORY_PAGES),
            io_slab_bytes: None,
            io_export_name: String::new(),
            io_cap_export_name: None,
            inject_pod_reserve: false,
            trim_unused_alloc: true,
        }
    }
}

/// Harmonic `surf://pods` custom-section manifest (`hottub.pod.v1`) matching
/// `hottub_wasm_core::pod::Manifest` byte-for-byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartPodManifest {
    pub id: String,
    pub version: String,
    pub name: String,
    pub publisher: String,
    pub summary: String,
    pub point: String,
}

fn is_canonical_pod_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 || !id.contains('.') {
        return false;
    }
    if id.starts_with('.') || id.ends_with('.') || id.contains("..") {
        return false;
    }
    id.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'))
}

/// Append a valid `hottub.pod.v1` custom section to an already-sealed `.wasm` module
/// (invoked after `wasm-opt` so debug stripping never discards the pod manifest).
pub fn append_pod_manifest_section(
    wasm: &[u8],
    manifest: &HeartPodManifest,
) -> Result<Vec<u8>, Vec<Diagnostic>> {
    if wasm.len() < 8 || &wasm[..8] != b"\0asm\x01\x00\x00\x00" {
        return Err(vec![Diagnostic::error(
            "HPOD001",
            "heart.pod_manifest",
            "cannot append hottub.pod.v1 to non-Wasm bytes",
            "Seal the .wasm binary first.",
        )]);
    }
    if !is_canonical_pod_id(&manifest.id) {
        return Err(vec![Diagnostic::error(
            "HPOD002",
            "heart.pod_manifest",
            format!("pod id `{}` is not canonical lowercase reverse-domain", manifest.id),
            "Use lowercase letters, digits, dots, and hyphens (e.g. dev.hottub.heart.word-count).",
        )]);
    }
    if !matches!(manifest.point.as_str(), "measure.text.v1" | "transform.text.v1") {
        return Err(vec![Diagnostic::error(
            "HPOD003",
            "heart.pod_manifest",
            format!("unknown Harmonic pod seam `{}`", manifest.point),
            "Use measure.text.v1 or transform.text.v1.",
        )]);
    }
    let fields = [
        manifest.id.as_str(),
        manifest.version.as_str(),
        manifest.name.as_str(),
        manifest.publisher.as_str(),
        manifest.summary.as_str(),
        manifest.point.as_str(),
    ];
    for f in fields {
        if f.is_empty() || f.len() > 512 {
            return Err(vec![Diagnostic::error(
                "HPOD004",
                "heart.pod_manifest",
                "pod manifest fields must be 1..=512 UTF-8 bytes",
                "Populate id, version, name, publisher, summary, and point.",
            )]);
        }
    }
    const SECTION_NAME: &str = "hottub.pod.v1";
    let mut body = Vec::with_capacity(256);
    write_uleb128(&mut body, SECTION_NAME.len() as u32);
    body.extend_from_slice(SECTION_NAME.as_bytes());
    for f in fields {
        write_uleb128(&mut body, f.len() as u32);
        body.extend_from_slice(f.as_bytes());
    }
    let mut out = Vec::with_capacity(wasm.len() + 1 + 5 + body.len());
    out.extend_from_slice(wasm);
    out.push(0x00); // Custom section id
    write_uleb128(&mut out, body.len() as u32);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Receipt emitted by [`seal_heart_wasm_with_slab`].
#[derive(Clone, Debug)]
pub struct HeartWasmSlabReceipt {
    pub wasm_bytes: Vec<u8>,
    pub audit: BloodWasmAuditReport,
    pub slab_offset: Option<u32>,
    pub slab_bytes: Option<u32>,
    pub min_safe_offset: u32,
    pub trimmed_exports: Vec<String>,
}

fn read_uleb128(buf: &[u8], pos: &mut usize) -> Option<u32> {
    let mut result = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = *buf.get(*pos)?;
        *pos += 1;
        result |= u32::from(byte & 0x7F).checked_shl(shift)?;
        if (byte & 0x80) == 0 {
            return Some(result);
        }
        shift += 7;
    }
    None
}

fn read_sleb128_i64(buf: &[u8], pos: &mut usize) -> Option<i64> {
    let mut result = 0i64;
    let mut shift = 0u32;
    for _ in 0..10 {
        let byte = *buf.get(*pos)?;
        *pos += 1;
        result |= i64::from(byte & 0x7F) << shift;
        shift += 7;
        if (byte & 0x80) == 0 {
            if shift < 64 && (byte & 0x40) != 0 {
                result |= !0i64 << shift;
            }
            return Some(result);
        }
    }
    None
}

fn write_uleb128(out: &mut Vec<u8>, mut val: u32) {
    loop {
        let mut byte = (val & 0x7F) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

fn write_sleb128_i32(out: &mut Vec<u8>, mut val: i32) {
    loop {
        let byte = (val & 0x7F) as u8;
        val >>= 7;
        let done = (val == 0 && (byte & 0x40) == 0) || (val == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

/// Exact Wasm 1.0 + bulk-memory instruction scanner returning
/// `(direct_callees, max_mem_offset, uses_memory_grow)`.
fn scan_function_code(code: &[u8]) -> Result<(Vec<u32>, u32, bool), &'static str> {
    let mut callees = Vec::new();
    let mut max_mem_offset = 0u32;
    let mut uses_memory_grow = false;
    let mut last_i32_const: Option<u32> = None;
    let mut pc = 0usize;
    let mut depth = 0usize;

    while pc < code.len() {
        let op = code[pc];
        pc += 1;
        let mut next_i32_const: Option<u32> = None;
        match op {
            0x02..=0x04 => {
                // block / loop / if: read blocktype (0x40, valtype, or s33 typeidx)
                let b = *code.get(pc).ok_or("truncated blocktype")?;
                if matches!(b, 0x40 | 0x7F | 0x7E | 0x7D | 0x7C) {
                    pc += 1;
                } else {
                    read_sleb128_i64(code, &mut pc).ok_or("invalid blocktype leb")?;
                }
                depth += 1;
            }
            0x0B => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            0x10 => {
                // call funcidx
                let idx = read_uleb128(code, &mut pc).ok_or("truncated call target")?;
                callees.push(idx);
            }
            0x0C | 0x0D | 0x20..=0x24 => {
                read_uleb128(code, &mut pc).ok_or("truncated index immediate")?;
            }
            0x41 => {
                let v = read_sleb128_i64(code, &mut pc).ok_or("truncated i32.const")?;
                if (0..=4 * 1024 * 1024).contains(&v) {
                    next_i32_const = Some(v as u32);
                }
            }
            0x42 => {
                read_sleb128_i64(code, &mut pc).ok_or("truncated i64.const")?;
            }
            0x43 => {
                pc = pc.checked_add(4).ok_or("truncated f32.const")?;
            }
            0x44 => {
                pc = pc.checked_add(8).ok_or("truncated f64.const")?;
            }
            0x0E => {
                // br_table
                let n = read_uleb128(code, &mut pc).ok_or("truncated br_table count")?;
                for _ in 0..=n {
                    read_uleb128(code, &mut pc).ok_or("truncated br_table entry")?;
                }
            }
            0x11 => {
                // call_indirect typeidx tableidx
                read_uleb128(code, &mut pc).ok_or("truncated call_indirect type")?;
                read_uleb128(code, &mut pc).ok_or("truncated call_indirect table")?;
            }
            0x28..=0x3E => {
                // memory load/store: align, offset
                let _align = read_uleb128(code, &mut pc).ok_or("truncated memarg align")?;
                let offset = read_uleb128(code, &mut pc).ok_or("truncated memarg offset")?;
                // Account for both `i32.const 0; load offset=X` (LLVM) and
                // `i32.const X; load offset=0` (Binaryen), plus 16B safety pad.
                let base = last_i32_const.unwrap_or(0);
                let end_off = base.saturating_add(offset).saturating_add(16);
                if end_off <= 4 * 1024 * 1024 && end_off > max_mem_offset {
                    max_mem_offset = end_off;
                }
            }
            0x3F | 0x40 => {
                // memory.size / memory.grow: 1-byte memidx
                if op == 0x40 {
                    uses_memory_grow = true;
                }
                pc = pc.checked_add(1).ok_or("truncated memidx")?;
            }
            0xFC => {
                let sub = read_uleb128(code, &mut pc).ok_or("truncated 0xFC sub-opcode")?;
                match sub {
                    0..=7 => {}
                    8 | 12 | 14 => {
                        read_uleb128(code, &mut pc).ok_or("truncated bulk-memory imm1")?;
                        read_uleb128(code, &mut pc).ok_or("truncated bulk-memory imm2")?;
                    }
                    9 | 13 | 15 | 16 | 17 => {
                        read_uleb128(code, &mut pc).ok_or("truncated bulk-memory imm")?;
                    }
                    10 => {
                        pc = pc.checked_add(2).ok_or("truncated memory.copy")?;
                    }
                    11 => {
                        pc = pc.checked_add(1).ok_or("truncated memory.fill")?;
                    }
                    _ => return Err("unsupported 0xFC opcode in slab scanner"),
                }
            }
            _ => {}
        }
        last_i32_const = next_i32_const;
    }
    Ok((callees, max_mem_offset, uses_memory_grow))
}

fn is_trimmable_internal_export(name: &str) -> bool {
    name == "blood_alloc"
        || name == "blood_free"
        || name == "__blood_last_trap_ptr"
        || name == "__wasm_call_ctors"
        || name.ends_with("_root")
}

/// Apply Heart's Lean 4–gated static Wasm I/O slab injection and unreachable-allocator
/// export trimming pass, then validate the output fail-closed in `HottubWasm`.
pub fn seal_heart_wasm_with_slab(
    raw_wasm: &[u8],
    opts: &HeartWasmSlabOptions,
) -> Result<HeartWasmSlabReceipt, Vec<Diagnostic>> {
    if raw_wasm.len() < 8 || &raw_wasm[..8] != b"\0asm\x01\x00\x00\x00" {
        return Err(vec![Diagnostic::error(
            "HSLAB001",
            "heart.wasm_slab",
            "input is not a valid WebAssembly 1.0 binary",
            "Pass a compiled .wasm module.",
        )]);
    }

    let loaded = load_module(raw_wasm).map_err(|e| {
        vec![Diagnostic::error(
            "HSLAB002",
            "heart.wasm_slab",
            format!("failed to decode input Wasm module: {e:?}"),
            "Verify the module compiles cleanly with `heart build-wasm`.",
        )]
    })?;

    if !loaded.imports.is_empty() {
        return Err(vec![Diagnostic::error(
            "HSLAB003",
            "heart.wasm_slab",
            format!(
                "static I/O slab pass requires zero host imports (found {})",
                loaded.imports.len()
            ),
            "Keep zero-import Heart cartridges `caps: []` with no host imports.",
        )]);
    }

    let max_pages = opts.max_pages;
    if max_pages == 0 || max_pages > HEART_MAX_MEMORY_PAGES {
        return Err(vec![Diagnostic::error(
            "HSLAB004",
            "heart.wasm_slab",
            format!("max_pages {max_pages} outside Lean 4 ceiling 1..={HEART_MAX_MEMORY_PAGES}"),
            "Use --max-pages <= 64.",
        )]);
    }

    // 1. Scan all defined function bodies for call graph, memory.grow, and highest static BSS offset.
    let mut call_graph: Vec<Vec<u32>> = Vec::with_capacity(loaded.bodies.len());
    let mut func_uses_grow: Vec<bool> = Vec::with_capacity(loaded.bodies.len());
    let mut max_static_addr: u32 = 65_536;

    for g in &loaded.globals {
        if let WasmVal::I32(v) = g.init
            && v > 0
            && (v as u32) > max_static_addr
        {
            max_static_addr = v as u32;
        }
    }
    for seg in &loaded.data_segments {
        let end = (seg.offset as u32).saturating_add(seg.bytes.len() as u32);
        if end > max_static_addr {
            max_static_addr = end;
        }
    }
    for body in &loaded.bodies {
        let (callees, max_off, uses_grow) = scan_function_code(&body.code).map_err(|msg| {
            vec![Diagnostic::error(
                "HSLAB005",
                "heart.wasm_slab",
                format!("instruction scan failed: {msg}"),
                "Ensure cartridge targets Wasm 1.0 MVP / bulk-memory without SIMD128.",
            )]
        })?;
        // Only treat realistic static addresses inside linear memory (not large wrapped constants)
        // as BSS offsets; if an offset exceeds initial memory, we conservatively include it up to 4 MiB.
        if max_off <= 4 * 1024 * 1024 && max_off > max_static_addr {
            max_static_addr = max_off;
        }
        call_graph.push(callees);
        func_uses_grow.push(uses_grow);
    }

    // 2. Partition exports & prove `blood_alloc` is unreachable before trimming!
    let blood_alloc_idx = loaded
        .exports
        .iter()
        .find(|e| e.kind == 0x00 && e.name == "blood_alloc")
        .map(|e| e.index);

    let mut kept_func_roots = Vec::new();
    let mut trimmed_exports = Vec::new();
    for exp in &loaded.exports {
        if opts.io_slab_bytes.is_some()
            && (exp.name == opts.io_export_name
                || opts.io_cap_export_name.as_deref() == Some(exp.name.as_str()))
        {
            return Err(vec![Diagnostic::error(
                "HSLAB006",
                "heart.wasm_slab",
                format!("module already exports `{}`", exp.name),
                "Omit --io-slab if the guest already exports static slab pointers.",
            )]);
        }
        if opts.trim_unused_alloc && exp.kind == 0x00 && is_trimmable_internal_export(&exp.name) {
            trimmed_exports.push(exp.name.clone());
        } else if exp.kind == 0x00 {
            kept_func_roots.push(exp.index);
        }
    }

    // Prove neither `blood_alloc` nor `memory.grow` is reachable from any kept public
    // export or indirect funcref table target whenever trimming allocator exports or
    // placing a static I/O slab into page-1 free memory.
    if opts.trim_unused_alloc || opts.io_slab_bytes.is_some() {
        let mut visited = BTreeSet::new();
        let mut queue = kept_func_roots.clone();
        for fidx in loaded.table_elems.iter().flatten().copied() {
            queue.push(fidx);
        }
        while let Some(fidx) = queue.pop() {
            if !visited.insert(fidx) {
                continue;
            }
            if blood_alloc_idx == Some(fidx) {
                return Err(vec![Diagnostic::error(
                    "HSLAB007",
                    "heart.wasm_slab",
                    "cannot seal zero-alloc slab: `blood_alloc` is transitively reachable from a public export or funcref table",
                    "Ensure all public exports stay zero-allocation (`@budget(max_heap_allocs: 0)`).",
                )]);
            }
            if func_uses_grow.get(fidx as usize).copied().unwrap_or(false) {
                return Err(vec![Diagnostic::error(
                    "HSLAB007",
                    "heart.wasm_slab",
                    format!("cannot seal zero-alloc slab: `memory.grow` is reachable in func #{fidx}"),
                    "Keep zero-alloc cartridges free of heap growth on public entry points.",
                )]);
            }
            if let Some(children) = call_graph.get(fidx as usize) {
                for &c in children {
                    if !visited.contains(&c) {
                        queue.push(c);
                    }
                }
            }
        }
    }

    // 3. Compute & Lean 4–certify static I/O slab offset (if requested).
    let effective_max = match loaded.max_mem_pages {
        Some(ex) => ex.min(max_pages),
        None => max_pages,
    };
    let min_safe_offset = max_static_addr.saturating_add(512).max(65_536);
    let mut effective_initial_pages = loaded.initial_mem_pages;
    let (slab_offset_opt, slab_bytes_opt) = if let Some(slab_bytes) = opts.io_slab_bytes {
        if !(HEART_MIN_IO_SLAB_BYTES..=HEART_MAX_IO_SLAB_BYTES).contains(&slab_bytes) {
            return Err(vec![Diagnostic::error(
                "HSLAB008",
                "heart.wasm_slab",
                format!(
                    "io_slab_bytes {slab_bytes} outside Lean 4 bounds {HEART_MIN_IO_SLAB_BYTES}..={HEART_MAX_IO_SLAB_BYTES}"
                ),
                "Choose --io-slab between 96 and 131072 bytes.",
            )]);
        }
        // Align up to 4 KiB boundary above stack + data + BSS + 512B guard.
        let slab_offset = (min_safe_offset.saturating_add(4_095)) & !4_095;
        let needed_end = slab_offset.saturating_add(slab_bytes);
        let needed_pages = needed_end.saturating_add(65_535) / 65_536;
        effective_initial_pages = effective_initial_pages.max(needed_pages);
        if !admit_heart_wasm_io_slab(
            effective_initial_pages,
            effective_max,
            min_safe_offset,
            slab_offset,
            slab_bytes,
        ) {
            return Err(vec![Diagnostic::error(
                "HSLAB009",
                "heart.wasm_slab",
                format!(
                    "Lean 4 admit_heart_wasm_io_slab refused layout (init_pages={}, max_pages={}, min_safe={}, slab_offset={}, slab_bytes={})",
                    effective_initial_pages, effective_max, min_safe_offset, slab_offset, slab_bytes
                ),
                "Verify cartridge initial memory fits within max_pages <= 64 and static BSS fits below ceiling.",
            )]);
        }
        (Some(slab_offset), Some(slab_bytes))
    } else {
        (None, None)
    };

    let inject_cap = slab_offset_opt.is_some()
        && !opts.inject_pod_reserve
        && opts
            .io_cap_export_name
            .as_deref()
            .is_some_and(|s| !s.is_empty());
    let injected_func_count: u32 = if slab_offset_opt.is_some() {
        if inject_cap { 2 } else { 1 }
    } else {
        0
    };

    // 4. Locate or allocate the function type index for the injected slab / pod-reserve function(s).
    let existing_type = if opts.inject_pod_reserve {
        loaded
            .types
            .iter()
            .position(|t| t.params == [ValType::I32] && t.results == [ValType::I32])
            .map(|idx| idx as u32)
    } else {
        loaded
            .types
            .iter()
            .position(|t| t.params.is_empty() && t.results == [ValType::I32])
            .map(|idx| idx as u32)
    };
    let need_new_type = slab_offset_opt.is_some() && existing_type.is_none();
    let io_type_idx = existing_type.unwrap_or(loaded.types.len() as u32);
    let io_func_idx = loaded.func_type_indices.len() as u32;
    let io_cap_func_idx = io_func_idx + 1;

    // 5. Rewrite Wasm binary sections cleanly (dropping Custom sections id == 0).
    let mut out = Vec::with_capacity(raw_wasm.len() + 64);
    out.extend_from_slice(&raw_wasm[..8]);

    let mut cur = 8usize;
    while cur < raw_wasm.len() {
        let sec_id = raw_wasm[cur];
        cur += 1;
        let sec_len = read_uleb128(raw_wasm, &mut cur).ok_or_else(|| {
            vec![Diagnostic::error(
                "HSLAB010",
                "heart.wasm_slab",
                "truncated Wasm section length",
                "Rebuild .wasm cleanly.",
            )]
        })?;
        let end = cur.checked_add(sec_len as usize).ok_or_else(|| {
            vec![Diagnostic::error(
                "HSLAB010",
                "heart.wasm_slab",
                "Wasm section length overflow",
                "Rebuild .wasm cleanly.",
            )]
        })?;
        if end > raw_wasm.len() {
            return Err(vec![Diagnostic::error(
                "HSLAB010",
                "heart.wasm_slab",
                "truncated Wasm section payload",
                "Rebuild .wasm cleanly.",
            )]);
        }
        let payload = &raw_wasm[cur..end];
        cur = end;

        match sec_id {
            0 => {
                // Drop custom / DWARF / name sections unconditionally.
            }
            1 if need_new_type => {
                let mut pcur = 0usize;
                let count = read_uleb128(payload, &mut pcur).unwrap_or(0);
                let mut new_sec = Vec::with_capacity(payload.len() + 8);
                write_uleb128(&mut new_sec, count + 1);
                new_sec.extend_from_slice(&payload[pcur..]);
                if opts.inject_pod_reserve {
                    new_sec.extend_from_slice(&[0x60, 0x01, 0x7F, 0x01, 0x7F]); // (i32) -> i32
                } else {
                    new_sec.extend_from_slice(&[0x60, 0x00, 0x01, 0x7F]); // () -> i32
                }
                out.push(1);
                write_uleb128(&mut out, new_sec.len() as u32);
                out.extend_from_slice(&new_sec);
            }
            3 if slab_offset_opt.is_some() => {
                let mut pcur = 0usize;
                let count = read_uleb128(payload, &mut pcur).unwrap_or(0);
                let mut new_sec = Vec::with_capacity(payload.len() + 12);
                write_uleb128(&mut new_sec, count + injected_func_count);
                new_sec.extend_from_slice(&payload[pcur..]);
                write_uleb128(&mut new_sec, io_type_idx);
                if inject_cap {
                    write_uleb128(&mut new_sec, io_type_idx);
                }
                out.push(3);
                write_uleb128(&mut out, new_sec.len() as u32);
                out.extend_from_slice(&new_sec);
            }
            5 => {
                // Enforce sealed memory ceiling `effective_max <= 64`.
                let mut new_sec = Vec::with_capacity(12);
                write_uleb128(&mut new_sec, 1);
                new_sec.push(0x01); // flags: has maximum
                write_uleb128(&mut new_sec, effective_initial_pages);
                write_uleb128(&mut new_sec, effective_max);
                out.push(5);
                write_uleb128(&mut out, new_sec.len() as u32);
                out.extend_from_slice(&new_sec);
            }
            7 => {
                // Rebuild Export section: drop trimmed internal exports + add io_export_name (+ optional io_cap_export_name).
                let mut kept: Vec<(&str, u8, u32)> = Vec::new();
                for exp in &loaded.exports {
                    if opts.trim_unused_alloc
                        && exp.kind == 0x00
                        && is_trimmable_internal_export(&exp.name)
                    {
                        continue;
                    }
                    kept.push((exp.name.as_str(), exp.kind, exp.index));
                }
                if slab_offset_opt.is_some() {
                    kept.push((opts.io_export_name.as_str(), 0x00, io_func_idx));
                    if let Some(cap_name) = opts.io_cap_export_name.as_deref()
                        && inject_cap
                    {
                        kept.push((cap_name, 0x00, io_cap_func_idx));
                    }
                }
                let mut new_sec = Vec::with_capacity(payload.len() + 64);
                write_uleb128(&mut new_sec, kept.len() as u32);
                for (name, kind, idx) in kept {
                    write_uleb128(&mut new_sec, name.len() as u32);
                    new_sec.extend_from_slice(name.as_bytes());
                    new_sec.push(kind);
                    write_uleb128(&mut new_sec, idx);
                }
                out.push(7);
                write_uleb128(&mut out, new_sec.len() as u32);
                out.extend_from_slice(&new_sec);
            }
            10 if slab_offset_opt.is_some() => {
                let slab_offset = slab_offset_opt.expect("checked");
                let slab_bytes = slab_bytes_opt.expect("checked");
                let mut pcur = 0usize;
                let count = read_uleb128(payload, &mut pcur).unwrap_or(0);
                let mut body = Vec::with_capacity(80);
                if opts.inject_pod_reserve {
                    // Harmonic Pod bump allocator `reserve(len: i32) -> i32` over
                    // Lean 4–verified static slab `[slab_offset, slab_offset + slab_bytes)`:
                    //   cursor word at `slab_offset` (starts 0), heap_base = `slab_offset + 16`,
                    //   slab_end = `slab_offset + slab_bytes`.
                    // Rejects negative/oversized requests with 0 without moving cursor.
                    let cursor = slab_offset as i32;
                    let heap_base = (slab_offset + 16) as i32;
                    let slab_end = (slab_offset + slab_bytes) as i32;
                    // 1 local declaration group: 3 i32 locals (1=base, 2=next_cur, 3=fits)
                    body.extend_from_slice(&[0x01, 0x03, 0x7F]);
                    // base = load(cursor); if base == 0 { base = heap_base; }
                    body.push(0x41);
                    write_sleb128_i32(&mut body, cursor);
                    body.extend_from_slice(&[0x28, 0x02, 0x00]); // i32.load align=2 offset=0
                    body.extend_from_slice(&[0x22, 0x01]);       // local.tee 1
                    body.push(0x45);                             // i32.eqz
                    body.extend_from_slice(&[0x04, 0x40]);       // if (empty)
                    body.push(0x41);
                    write_sleb128_i32(&mut body, heap_base);
                    body.extend_from_slice(&[0x21, 0x01]);       // local.set 1
                    body.push(0x0B);                             // end
                    // fits = (len <=_u (slab_end - base))
                    body.extend_from_slice(&[0x20, 0x00]);       // local.get 0 (len)
                    body.push(0x41);
                    write_sleb128_i32(&mut body, slab_end);
                    body.extend_from_slice(&[0x20, 0x01]);       // local.get 1 (base)
                    body.push(0x6B);                             // i32.sub
                    body.push(0x4D);                             // i32.le_u
                    body.extend_from_slice(&[0x21, 0x03]);       // local.set 3 (fits)
                    // next_cur = (base + len + 3) & -4
                    body.extend_from_slice(&[0x20, 0x01]);       // local.get 1
                    body.extend_from_slice(&[0x20, 0x00]);       // local.get 0
                    body.push(0x6A);                             // i32.add
                    body.push(0x41);
                    write_sleb128_i32(&mut body, 3);
                    body.push(0x6A);                             // i32.add
                    body.push(0x41);
                    write_sleb128_i32(&mut body, -4);
                    body.push(0x71);                             // i32.and
                    body.extend_from_slice(&[0x21, 0x02]);       // local.set 2 (next_cur)
                    // if fits { store(cursor, next_cur); return base; } else { return 0; }
                    body.extend_from_slice(&[0x20, 0x03]);       // local.get 3
                    body.extend_from_slice(&[0x04, 0x7F]);       // if (result i32)
                    body.push(0x41);
                    write_sleb128_i32(&mut body, cursor);
                    body.extend_from_slice(&[0x20, 0x02]);       // local.get 2
                    body.extend_from_slice(&[0x36, 0x02, 0x00]); // i32.store align=2 offset=0
                    body.extend_from_slice(&[0x20, 0x01]);       // local.get 1
                    body.push(0x05);                             // else
                    body.extend_from_slice(&[0x41, 0x00]);       // i32.const 0
                    body.push(0x0B);                             // end
                    body.push(0x0B);                             // end fn
                } else {
                    body.push(0x00); // 0 local declarations
                    body.push(0x41); // i32.const
                    write_sleb128_i32(&mut body, slab_offset as i32);
                    body.push(0x0B); // end
                }

                let mut new_sec = Vec::with_capacity(payload.len() + body.len() * 2 + 16);
                write_uleb128(&mut new_sec, count + injected_func_count);
                new_sec.extend_from_slice(&payload[pcur..]);
                write_uleb128(&mut new_sec, body.len() as u32);
                new_sec.extend_from_slice(&body);

                if inject_cap {
                    let mut cap_body = Vec::with_capacity(10);
                    cap_body.push(0x00); // 0 local declarations
                    cap_body.push(0x41); // i32.const
                    write_sleb128_i32(&mut cap_body, slab_bytes as i32);
                    cap_body.push(0x0B); // end
                    write_uleb128(&mut new_sec, cap_body.len() as u32);
                    new_sec.extend_from_slice(&cap_body);
                }

                out.push(10);
                write_uleb128(&mut out, new_sec.len() as u32);
                out.extend_from_slice(&new_sec);
            }
            _ => {
                out.push(sec_id);
                write_uleb128(&mut out, sec_len);
                out.extend_from_slice(payload);
            }
        }
    }

    // 6. Fail-closed post-transform verification inside HottubWasm!
    let mut policy = BloodBridgePolicy::pure_default();
    policy.max_memory_pages = effective_max;
    let audit = audit_blood_wasm(&out, None, &policy)?;

    Ok(HeartWasmSlabReceipt {
        wasm_bytes: out,
        audit,
        slab_offset: slab_offset_opt,
        slab_bytes: slab_bytes_opt,
        min_safe_offset,
        trimmed_exports,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hottub_wasm_vm::{NoHostEnv, WasmVm};

    fn push_sec(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
        out.push(id);
        write_uleb128(out, payload.len() as u32);
        out.extend_from_slice(payload);
    }

    fn build_synthetic_cartridge(step_calls_alloc: bool) -> Vec<u8> {
        let mut wasm = b"\0asm\x01\x00\x00\x00".to_vec();
        // Type 0: () -> i32
        push_sec(&mut wasm, 1, &[1, 0x60, 0x00, 0x01, 0x7F]);
        // 2 funcs: func 0 = blood_alloc, func 1 = robot_skill_step
        push_sec(&mut wasm, 3, &[2, 0, 0]);
        // Memory: min 2 pages, no max (unsealed)
        push_sec(&mut wasm, 5, &[1, 0x00, 2]);
        // Exports: memory, blood_alloc (func 0), robot_skill_step (func 1)
        let mut exp = Vec::new();
        exp.push(3);
        exp.push(6);
        exp.extend_from_slice(b"memory");
        exp.push(0x02);
        exp.push(0);
        exp.push(11);
        exp.extend_from_slice(b"blood_alloc");
        exp.push(0x00);
        exp.push(0);
        exp.push(16);
        exp.extend_from_slice(b"robot_skill_step");
        exp.push(0x00);
        exp.push(1);
        push_sec(&mut wasm, 7, &exp);
        // Code:
        // func 0 (blood_alloc): i32.const 65536; end
        let f0: &[u8] = &[0x00, 0x41, 0x80, 0x80, 0x04, 0x0B];
        // func 1 (step): either calls func 0 or returns 0
        let f1: &[u8] = if step_calls_alloc {
            &[0x00, 0x10, 0x00, 0x0B]
        } else {
            &[0x00, 0x41, 0x00, 0x0B]
        };
        let mut code = Vec::new();
        code.push(2);
        code.push(f0.len() as u8);
        code.extend_from_slice(f0);
        code.push(f1.len() as u8);
        code.extend_from_slice(f1);
        push_sec(&mut wasm, 10, &code);
        wasm
    }

    #[test]
    fn injects_lean4_admitted_slab_and_trims_unreachable_alloc() {
        let raw = build_synthetic_cartridge(false);
        let rec = seal_heart_wasm_with_slab(&raw, &HeartWasmSlabOptions::robot_skill_default(32))
            .expect("zero-alloc cartridge must seal cleanly");
        let slab_off = rec.slab_offset.expect("slab offset injected");
        assert!(slab_off >= 65_536 + 512);
        assert_eq!(slab_off % 16, 0);
        assert_eq!(rec.slab_bytes, Some(128));
        assert_eq!(rec.trimmed_exports, vec![String::from("blood_alloc")]);
        assert_eq!(rec.audit.max_memory_pages, Some(32));

        // Execute the injected export directly inside zero-dep HottubWasm!
        let mut inst = WasmVm::instantiate(&rec.wasm_bytes, 1_000).expect("instantiate");
        let got = inst
            .call_export("robot_skill_io_ptr", &[], &mut NoHostEnv)
            .expect("call robot_skill_io_ptr");
        assert_eq!(got, vec![WasmVal::I32(slab_off as i32)]);
    }

    #[test]
    fn injects_128kib_http_ssr_slab_with_io_cap_and_auto_pages() {
        let raw = build_synthetic_cartridge(false);
        let rec = seal_heart_wasm_with_slab(&raw, &HeartWasmSlabOptions::http_ssr_default(32))
            .expect("128 KiB HTTP SSR slab must seal cleanly");
        let slab_off = rec.slab_offset.expect("slab offset injected");
        assert_eq!(rec.slab_bytes, Some(131_072));
        assert!(rec.audit.initial_memory_pages >= 4);
        assert_eq!(rec.audit.max_memory_pages, Some(32));

        let mut inst = WasmVm::instantiate(&rec.wasm_bytes, 1_000).expect("instantiate");
        assert_eq!(
            inst.call_export("hottub_http_io_ptr", &[], &mut NoHostEnv)
                .expect("ptr"),
            vec![WasmVal::I32(slab_off as i32)]
        );
        assert_eq!(
            inst.call_export("hottub_http_io_cap", &[], &mut NoHostEnv)
                .expect("cap"),
            vec![WasmVal::I32(131_072)]
        );
    }

    #[test]
    fn refuses_slab_and_trim_when_blood_alloc_is_reachable() {
        let raw = build_synthetic_cartridge(true);
        let err = seal_heart_wasm_with_slab(&raw, &HeartWasmSlabOptions::robot_skill_default(32))
            .expect_err("reachable blood_alloc must fail closed");
        assert_eq!(err[0].code, "HSLAB007");
    }

    #[test]
    fn injects_harmonic_pod_reserve_bump_allocator_and_hottub_pod_v1_manifest() {
        let raw = build_synthetic_cartridge(false);
        let rec = seal_heart_wasm_with_slab(&raw, &HeartWasmSlabOptions::harmonic_pod_default(16))
            .expect("harmonic pod reserve slab must seal cleanly");
        let slab_off = rec.slab_offset.expect("slab offset");
        assert_eq!(rec.slab_bytes, Some(65_536));
        assert!(rec.audit.initial_memory_pages >= 3);
        assert_eq!(rec.audit.max_memory_pages, Some(16));

        let with_manifest = append_pod_manifest_section(
            &rec.wasm_bytes,
            &HeartPodManifest {
                id: String::from("dev.hottub.heart.test-pod"),
                version: String::from("0.1.0"),
                name: String::from("Test Pod"),
                publisher: String::from("Hottub Harmonic"),
                summary: String::from("Verifies Heart pod reserve bump allocator."),
                point: String::from("measure.text.v1"),
            },
        )
        .expect("append hottub.pod.v1 manifest");
        assert!(with_manifest.windows(13).any(|w| w == b"hottub.pod.v1"));

        let mut inst = WasmVm::instantiate(&with_manifest, 5_000).expect("instantiate");
        let p1 = match inst
            .call_export("reserve", &[WasmVal::I32(13)], &mut NoHostEnv)
            .expect("reserve 13")[0]
        {
            WasmVal::I32(v) => v,
            _ => panic!("expected i32"),
        };
        let p2 = match inst
            .call_export("reserve", &[WasmVal::I32(20)], &mut NoHostEnv)
            .expect("reserve 20")[0]
        {
            WasmVal::I32(v) => v,
            _ => panic!("expected i32"),
        };
        assert_eq!(p1, (slab_off + 16) as i32);
        assert_eq!(p2, p1 + 16); // 13 rounded up to 4-byte alignment = 16!

        // Negative & oversized allocations fail closed with 0 and preserve cursor.
        assert_eq!(
            inst.call_export("reserve", &[WasmVal::I32(-1)], &mut NoHostEnv)
                .expect("reserve -1"),
            vec![WasmVal::I32(0)]
        );
        assert_eq!(
            inst.call_export("reserve", &[WasmVal::I32(100_000)], &mut NoHostEnv)
                .expect("reserve oversized"),
            vec![WasmVal::I32(0)]
        );
        let p3 = match inst
            .call_export("reserve", &[WasmVal::I32(8)], &mut NoHostEnv)
            .expect("reserve 8")[0]
        {
            WasmVal::I32(v) => v,
            _ => panic!("expected i32"),
        };
        assert_eq!(p3, p2 + 20);
    }
}
