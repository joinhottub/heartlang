// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![forbid(unsafe_code)]

//! **`heart`** — Zero-third-party-dependency LeanRust toolchain CLI for **Heart
//! (`Heart by Hottub`)**, Hottub's surgical MIT fork of `anomalyco/blood` paired
//! with Lean 4.35.0 proofs and first-class deterministic music primitives.

/// As the standard one, but nobody has to read to the end: `heart setup | head -1` still sets everything up.
macro_rules! println {
    ($($said:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($said)*);
    }};
}

/// The same without a new line.
macro_rules! print {
    ($($said:tt)*) => {{
        use std::io::Write as _;
        let _ = write!(std::io::stdout(), $($said)*);
    }};
}

mod files;
mod home;
mod project;
mod setup;
mod start;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use heart_core::music::{generate_euclidean_heartbeat_score, ScaleKind};
use heart_core::prove_bridge::extract_certified_to_leanrust;
use heart_core::sonify::{sonify_build_outcome, BuildOutcome};
use heart_core::toolchain::{
    audit_and_seal_heart_wasm, audit_heart_source, heart_wasm_build_flags, HeartBuildProfile,
};
use heart_core::wasm_slab::{
    append_pod_manifest_section, seal_heart_wasm_with_slab, HeartPodManifest, HeartWasmSlabOptions,
};
use heart_core::{
    HEART_COMMUNITY_URL, HEART_REPO_URL, HEART_SCORE_SCHEMA, HEART_SITE_URL,
    HEART_UPSTREAM_BRANCH, HEART_UPSTREAM_COMMIT, HEART_UPSTREAM_REPO, HEART_VERSION,
};
use heart_verified::{
    CERTIFICATE_FINGERPRINT, HEART_MAX_GAIN_BPS, HEART_MAX_MEMORY_PAGES, HEART_MAX_STACK_BYTES,
    HEART_PPQN, LEANRUST_KERNEL_COUNT, LEANRUST_SUBSTANTIVE_THEOREM_COUNT, LEAN_TOOLCHAIN,
};
use hottub_blood_core::{audit_blood_wasm, BloodBridgePolicy, BloodNeedsSet, BloodTargetProfile};
use hottub_web_primitives::JsonValue;

fn resolve_wasm_opt() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("HEART_WASM_OPT_BIN").or_else(|_| env::var("WASM_OPT_BIN")) {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }
    for candidate in ["/opt/homebrew/bin/wasm-opt", "/usr/local/bin/wasm-opt"] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    Some(PathBuf::from("wasm-opt"))
}

fn cmd_version() -> ExitCode {
    let mut obj = BTreeMap::new();
    obj.insert("language".into(), JsonValue::Str("Heart by Hottub".into()));
    obj.insert("version".into(), JsonValue::Str(HEART_VERSION.into()));
    obj.insert("repository".into(), JsonValue::Str(HEART_REPO_URL.into()));
    obj.insert("site".into(), JsonValue::Str(HEART_SITE_URL.into()));
    obj.insert("community".into(), JsonValue::Str(HEART_COMMUNITY_URL.into()));
    obj.insert(
        "upstream".into(),
        JsonValue::Str(format!("{HEART_UPSTREAM_REPO} ({HEART_UPSTREAM_BRANCH} @ {HEART_UPSTREAM_COMMIT})")),
    );
    obj.insert("license".into(), JsonValue::Str("MIT (upstream) / Apache-2.0 OR MIT (overlay)".into()));
    obj.insert("leanToolchain".into(), JsonValue::Str(LEAN_TOOLCHAIN.into()));
    obj.insert("verifiedKernels".into(), JsonValue::Int(LEANRUST_KERNEL_COUNT as i64));
    obj.insert(
        "substantiveTheorems".into(),
        JsonValue::Int(LEANRUST_SUBSTANTIVE_THEOREM_COUNT as i64),
    );
    obj.insert(
        "certificateFingerprint".into(),
        JsonValue::Str(CERTIFICATE_FINGERPRINT.into()),
    );
    obj.insert("musicSchema".into(), JsonValue::Str(HEART_SCORE_SCHEMA.into()));
    obj.insert("musicPpqn".into(), JsonValue::Int(HEART_PPQN as i64));
    obj.insert("earSafeGainCeilingBps".into(), JsonValue::Int(i64::from(HEART_MAX_GAIN_BPS)));
    obj.insert(
        "wasmDefaults".into(),
        JsonValue::Str(format!(
            "BLOOD_CPU=-mno-simd128 --wasm-stack-size {HEART_MAX_STACK_BYTES} --max-memory <= {HEART_MAX_MEMORY_PAGES} pages caps:[]"
        )),
    );
    println!("{}", JsonValue::Object(obj).to_json_string());
    ExitCode::SUCCESS
}

fn cmd_beat(args: &[String]) -> ExitCode {
    let mut title = String::from("Heart Euclidean Pulse");
    let mut bpm: u32 = 96;
    let mut root: u8 = 62; // D4
    let mut scale = ScaleKind::Dorian;
    let mut pulses: usize = 5;
    let mut steps: usize = 8;
    let mut bars: u32 = 2;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--title" if i + 1 < args.len() => {
                title = args[i + 1].clone();
                i += 2;
            }
            "--bpm" if i + 1 < args.len() => {
                bpm = args[i + 1].parse().unwrap_or(bpm);
                i += 2;
            }
            "--root" if i + 1 < args.len() => {
                root = args[i + 1].parse().unwrap_or(root);
                i += 2;
            }
            "--scale" if i + 1 < args.len() => {
                if let Some(s) = ScaleKind::parse(&args[i + 1]) {
                    scale = s;
                }
                i += 2;
            }
            "--pulses" if i + 1 < args.len() => {
                pulses = args[i + 1].parse().unwrap_or(pulses);
                i += 2;
            }
            "--steps" if i + 1 < args.len() => {
                steps = args[i + 1].parse().unwrap_or(steps);
                i += 2;
            }
            "--bars" if i + 1 < args.len() => {
                bars = args[i + 1].parse().unwrap_or(bars);
                i += 2;
            }
            _ => i += 1,
        }
    }

    match generate_euclidean_heartbeat_score(&title, bpm, root, scale, pulses, steps, bars) {
        Ok(score) => {
            println!("{}", score.to_json_value().to_json_string());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("heart beat refused: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_sonify(args: &[String]) -> ExitCode {
    let raw = args.first().map(String::as_str).unwrap_or("certified");
    let Some(outcome) = BuildOutcome::parse(raw) else {
        eprintln!("heart sonify: unknown outcome `{raw}` (use certified|passed|warning|refused)");
        return ExitCode::from(2);
    };
    let score = sonify_build_outcome(outcome);
    println!("{}", score.to_json_value().to_json_string());
    ExitCode::SUCCESS
}

fn cmd_inspect(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: heart inspect <file.blood|file.heart> [--pkg <package.blood>]");
        return ExitCode::from(2);
    };
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("heart inspect: read `{path}` failed: {e}");
            return ExitCode::from(1);
        }
    };
    let mut pkg_text = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--pkg" && i + 1 < args.len() {
            pkg_text = fs::read_to_string(&args[i + 1]).ok();
            i += 2;
        } else {
            i += 1;
        }
    }
    let rep = audit_heart_source(
        &src,
        pkg_text.as_deref(),
        BloodTargetProfile::Wasm32Pure,
        BloodNeedsSet::NONE,
    );
    println!("{}", rep.to_json_value().to_json_string());
    if rep.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_prove(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("usage: heart prove <file.blood|file.heart> [--out <certified.rs>]");
        return ExitCode::from(2);
    };
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("heart prove: read `{path}` failed: {e}");
            return ExitCode::from(1);
        }
    };
    let mut out_path: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }
    match extract_certified_to_leanrust(&src) {
        Ok(res) => {
            if let Some(p) = out_path {
                if let Err(e) = fs::write(&p, &res.emitted_leanrust_rs) {
                    eprintln!("heart prove: write `{}` failed: {e}", p.display());
                    return ExitCode::from(1);
                }
                eprintln!(
                    "{} marked function(s) are in {} now. `leanrust prove {}` lets Lean prove them: https://github.com/joinhottub/leanrust",
                    res.functions.len(),
                    p.display(),
                    p.display()
                );
            } else {
                print!("{}", res.emitted_leanrust_rs);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("heart prove refused: {e}");
            ExitCode::from(1)
        }
    }
}

/// `heart test` takes the machine that Heart's tests are made for: it needs no C compiler, and every run is the same.
fn cmd_test(args: &[String]) -> ExitCode {
    let other = ["--engine", "--release", "--asan", "--tsan", "--ubsan", "--fuzz", "--guard", "--trace", "--list"];
    let machine = !args.iter().any(|a| other.iter().any(|flag| a.starts_with(flag)));
    let own = if machine { vec!["--engine".to_string(), "vm".to_string()] } else { Vec::new() };
    project::command("test", &[own.as_slice(), args].concat(), &[])
}

fn cmd_build_wasm(args: &[String]) -> ExitCode {
    if !HeartBuildProfile::canonical_wasm_mvp().is_admitted() {
        eprintln!("heart build-wasm: Lean 4 profile check refused");
        return ExitCode::from(1);
    }
    let (cpu_flag, base_args) = heart_wasm_build_flags();
    // The first of them is the compiler's command, `build`.
    let all: Vec<String> = base_args[1..].iter().map(|a| a.to_string()).chain(args.iter().cloned()).collect();
    project::command(base_args[0], &all, &[("BLOOD_CPU", cpu_flag)])
}

fn cmd_seal_wasm(args: &[String]) -> ExitCode {
    let Some(in_path) = args.first() else {
        eprintln!(
            "usage: heart seal-wasm <input.wasm> <output.sealed.wasm> [--profile robot-skill|fleet-shadow|http-ssr|harmonic-pod] [--max-pages 64] [--io-slab <bytes>] [--io-export <name>] [--trim-alloc] [--opt]"
        );
        return ExitCode::from(2);
    };
    let Some(out_path) = args.get(1) else {
        eprintln!(
            "usage: heart seal-wasm <input.wasm> <output.sealed.wasm> [--profile robot-skill|fleet-shadow|http-ssr|harmonic-pod] [--max-pages 64] [--io-slab <bytes>] [--io-export <name>] [--trim-alloc] [--opt]"
        );
        return ExitCode::from(2);
    };
    let mut max_pages: u32 = HEART_MAX_MEMORY_PAGES;
    let mut io_slab_bytes: Option<u32> = None;
    let mut io_export_name = String::from("robot_skill_io_ptr");
    let mut io_cap_export_name: Option<String> = None;
    let mut inject_pod_reserve = false;
    let mut pod_id: Option<String> = None;
    let mut pod_version: Option<String> = None;
    let mut pod_name: Option<String> = None;
    let mut pod_publisher: Option<String> = None;
    let mut pod_summary: Option<String> = None;
    let mut pod_point: Option<String> = None;
    let mut trim_unused_alloc = false;
    let mut run_wasm_opt = false;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--profile" if i + 1 < args.len() => {
                match args[i + 1].as_str() {
                    "robot-skill" => {
                        max_pages = 32;
                        io_slab_bytes = Some(128);
                        io_export_name = String::from("robot_skill_io_ptr");
                        io_cap_export_name = None;
                        inject_pod_reserve = false;
                        trim_unused_alloc = true;
                        run_wasm_opt = true;
                    }
                    "fleet-shadow" => {
                        max_pages = 32;
                        io_slab_bytes = None;
                        io_cap_export_name = None;
                        inject_pod_reserve = false;
                        trim_unused_alloc = true;
                        run_wasm_opt = true;
                    }
                    "http-ssr" => {
                        max_pages = 32;
                        io_slab_bytes = Some(131_072);
                        io_export_name = String::from("hottub_http_io_ptr");
                        io_cap_export_name = Some(String::from("hottub_http_io_cap"));
                        inject_pod_reserve = false;
                        trim_unused_alloc = true;
                        run_wasm_opt = true;
                    }
                    "harmonic-pod" => {
                        max_pages = 16;
                        io_slab_bytes = Some(65_536);
                        io_export_name = String::from("reserve");
                        io_cap_export_name = None;
                        inject_pod_reserve = true;
                        trim_unused_alloc = true;
                        run_wasm_opt = true;
                    }
                    other => {
                        eprintln!(
                            "heart seal-wasm: unknown --profile `{other}` (use robot-skill|fleet-shadow|http-ssr|harmonic-pod)"
                        );
                        return ExitCode::from(2);
                    }
                }
                i += 2;
            }
            "--pod-id" if i + 1 < args.len() => {
                pod_id = Some(args[i + 1].clone());
                i += 2;
            }
            "--pod-version" if i + 1 < args.len() => {
                pod_version = Some(args[i + 1].clone());
                i += 2;
            }
            "--pod-name" if i + 1 < args.len() => {
                pod_name = Some(args[i + 1].clone());
                i += 2;
            }
            "--pod-publisher" if i + 1 < args.len() => {
                pod_publisher = Some(args[i + 1].clone());
                i += 2;
            }
            "--pod-summary" if i + 1 < args.len() => {
                pod_summary = Some(args[i + 1].clone());
                i += 2;
            }
            "--pod-point" if i + 1 < args.len() => {
                pod_point = Some(args[i + 1].clone());
                i += 2;
            }
            "--max-pages" if i + 1 < args.len() => {
                max_pages = args[i + 1].parse().unwrap_or(max_pages);
                i += 2;
            }
            "--io-slab" if i + 1 < args.len() => {
                match args[i + 1].parse::<u32>() {
                    Ok(v) => io_slab_bytes = Some(v),
                    Err(_) => {
                        eprintln!("heart seal-wasm: invalid --io-slab `{}`", args[i + 1]);
                        return ExitCode::from(2);
                    }
                }
                i += 2;
            }
            "--io-export" if i + 1 < args.len() => {
                io_export_name = args[i + 1].clone();
                i += 2;
            }
            "--io-cap-export" if i + 1 < args.len() => {
                io_cap_export_name = Some(args[i + 1].clone());
                i += 2;
            }
            "--trim-alloc" => {
                trim_unused_alloc = true;
                i += 1;
            }
            "--opt" => {
                run_wasm_opt = true;
                i += 1;
            }
            other => {
                eprintln!("heart seal-wasm: unknown flag `{other}`");
                return ExitCode::from(2);
            }
        }
    }
    let raw = match fs::read(Path::new(in_path)) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("heart seal-wasm: read `{in_path}` failed: {e}");
            return ExitCode::from(1);
        }
    };

    let (mut working_bytes, mut rep, slab_offset, slab_bytes, trimmed_exports) =
        if io_slab_bytes.is_some() || trim_unused_alloc {
            let slab_opts = HeartWasmSlabOptions {
                max_pages,
                io_slab_bytes,
                io_export_name,
                io_cap_export_name,
                inject_pod_reserve,
                trim_unused_alloc,
            };
            match seal_heart_wasm_with_slab(&raw, &slab_opts) {
                Ok(r) => (
                    r.wasm_bytes,
                    r.audit,
                    r.slab_offset,
                    r.slab_bytes,
                    r.trimmed_exports,
                ),
                Err(diags) => {
                    for d in diags {
                        eprintln!("heart seal-wasm refused [{}]: {}", d.code, d.message);
                    }
                    return ExitCode::from(1);
                }
            }
        } else {
            match audit_and_seal_heart_wasm(&raw, max_pages, None) {
                Ok((sealed, r)) => (sealed, r, None, None, Vec::new()),
                Err(diags) => {
                    for d in diags {
                        eprintln!("heart seal-wasm refused [{}]: {}", d.code, d.message);
                    }
                    return ExitCode::from(1);
                }
            }
        };

    if run_wasm_opt {
        let Some(wasm_opt_bin) = resolve_wasm_opt() else {
            eprintln!("heart seal-wasm --opt: wasm-opt binary not found");
            return ExitCode::from(1);
        };
        let pre_path = PathBuf::from(format!("{out_path}.preopt.tmp"));
        let post_path = PathBuf::from(format!("{out_path}.postopt.tmp"));
        if let Err(e) = fs::write(&pre_path, &working_bytes) {
            eprintln!("heart seal-wasm --opt: write temp failed: {e}");
            return ExitCode::from(1);
        }
        let status = Command::new(&wasm_opt_bin)
            .args([
                "-Oz",
                "--converge",
                "--enable-bulk-memory",
                "--disable-simd",
                "--strip-debug",
                "--strip-producers",
                "-o",
            ])
            .arg(&post_path)
            .arg(&pre_path)
            .status();
        let _ = fs::remove_file(&pre_path);
        match status {
            Ok(st) if st.success() => {}
            Ok(st) => {
                let _ = fs::remove_file(&post_path);
                eprintln!(
                    "heart seal-wasm --opt: wasm-opt exited with status {:?}",
                    st.code()
                );
                return ExitCode::from(1);
            }
            Err(e) => {
                let _ = fs::remove_file(&post_path);
                if e.kind() == std::io::ErrorKind::NotFound {
                    eprintln!("heart seal-wasm: this needs wasm-opt, and it is missing on this computer. It comes with Binaryen: `brew install binaryen`, or your Linux's package binaryen");
                } else {
                    eprintln!("heart seal-wasm --opt: failed to run wasm-opt: {e}");
                }
                return ExitCode::from(1);
            }
        }
        let mvp_path = PathBuf::from(format!("{out_path}.mvp.tmp"));
        let mvp_ok = Command::new(&wasm_opt_bin)
            .args([
                "-Oz",
                "--disable-bulk-memory",
                "--disable-sign-ext",
                "--disable-simd",
                "--strip-debug",
                "--strip-producers",
                "-o",
            ])
            .arg(&mvp_path)
            .arg(&post_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|st| st.success())
            || Command::new(&wasm_opt_bin)
                .args([
                    "-Oz",
                    "--disable-bulk-memory",
                    "--enable-sign-ext",
                    "--disable-simd",
                    "--strip-debug",
                    "--strip-producers",
                    "-o",
                ])
                .arg(&mvp_path)
                .arg(&post_path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|st| st.success());
        let opt_bytes = if mvp_ok {
            let _ = fs::remove_file(&post_path);
            match fs::read(&mvp_path) {
                Ok(b) => {
                    let _ = fs::remove_file(&mvp_path);
                    b
                }
                Err(e) => {
                    let _ = fs::remove_file(&mvp_path);
                    eprintln!("heart seal-wasm --opt: read mvp output failed: {e}");
                    return ExitCode::from(1);
                }
            }
        } else {
            let _ = fs::remove_file(&mvp_path);
            match fs::read(&post_path) {
                Ok(b) => {
                    let _ = fs::remove_file(&post_path);
                    b
                }
                Err(e) => {
                    let _ = fs::remove_file(&post_path);
                    eprintln!("heart seal-wasm --opt: read optimized output failed: {e}");
                    return ExitCode::from(1);
                }
            }
        };
        match audit_and_seal_heart_wasm(&opt_bytes, max_pages, None) {
            Ok((sealed, r)) => {
                working_bytes = sealed;
                rep = r;
            }
            Err(diags) => {
                for d in diags {
                    eprintln!(
                        "heart seal-wasm --opt refused post-opt [{}]: {}",
                        d.code, d.message
                    );
                }
                return ExitCode::from(1);
            }
        }
    }

    if let (Some(id), Some(point)) = (pod_id, pod_point) {
        let manifest = HeartPodManifest {
            id,
            version: pod_version.unwrap_or_else(|| String::from("0.1.0")),
            name: pod_name.unwrap_or_else(|| String::from("Heart Pod")),
            publisher: pod_publisher.unwrap_or_else(|| String::from("Hottub Harmonic")),
            summary: pod_summary
                .unwrap_or_else(|| String::from("Sandboxed Heart WebAssembly pod.")),
            point,
        };
        match append_pod_manifest_section(&working_bytes, &manifest) {
            Ok(stamped) => {
                working_bytes = stamped;
                let mut policy = BloodBridgePolicy::pure_default();
                policy.max_memory_pages = max_pages.clamp(1, HEART_MAX_MEMORY_PAGES);
                match audit_blood_wasm(&working_bytes, None, &policy) {
                    Ok(r) => {
                        rep = r;
                    }
                    Err(diags) => {
                        for d in diags {
                            eprintln!(
                                "heart seal-wasm pod manifest audit refused [{}]: {}",
                                d.code, d.message
                            );
                        }
                        return ExitCode::from(1);
                    }
                }
            }
            Err(diags) => {
                for d in diags {
                    eprintln!("heart seal-wasm pod manifest refused [{}]: {}", d.code, d.message);
                }
                return ExitCode::from(1);
            }
        }
    }

    if let Err(e) = fs::write(Path::new(out_path), &working_bytes) {
        eprintln!("heart seal-wasm: write `{out_path}` failed: {e}");
        return ExitCode::from(1);
    }

    let mut obj = BTreeMap::new();
    obj.insert("ok".into(), JsonValue::Bool(true));
    obj.insert("bytes".into(), JsonValue::Int(rep.byte_len as i64));
    obj.insert(
        "initialPages".into(),
        JsonValue::Int(i64::from(rep.initial_memory_pages)),
    );
    obj.insert(
        "maxPages".into(),
        JsonValue::Int(i64::from(rep.max_memory_pages.unwrap_or(max_pages))),
    );
    obj.insert(
        "proposals".into(),
        JsonValue::Array(
            rep.proposals
                .into_iter()
                .map(|s| JsonValue::Str(s.to_string()))
                .collect(),
        ),
    );
    if let Some(off) = slab_offset {
        obj.insert("slabOffset".into(), JsonValue::Int(i64::from(off)));
    }
    if let Some(sz) = slab_bytes {
        obj.insert("slabBytes".into(), JsonValue::Int(i64::from(sz)));
    }
    obj.insert(
        "trimmedExports".into(),
        JsonValue::Array(trimmed_exports.into_iter().map(JsonValue::Str).collect()),
    );
    obj.insert("wasmOpt".into(), JsonValue::Bool(run_wasm_opt));
    obj.insert("sha256".into(), JsonValue::Str(rep.sha256_hex));
    println!("{}", JsonValue::Object(obj).to_json_string());
    ExitCode::SUCCESS
}

const HELP: &str = "\
Begin
  heart new NAME        a small program with a rhythm and its tests
  heart check           read it for mistakes
  heart test            run its tests
  heart run             run it
  heart build           make a program of it (-o FILE, --release)
  heart run FILE.heart  one file, without a project; check, test and lint take one too

Read
  heart guide           the language; heart guide std: its library; heart guide list: everything
  heart skill           what a coding agent should read first (--write FOLDER saves it)
  heart COMMAND -h      more about one of the compiler's commands

Music and proofs
  heart beat            a beat, written down as notes (--bpm 96 --scale dorian --pulses 5 --steps 8 --bars 2)
  heart sonify WORD     how an outcome sounds: certified, passed, warning or refused
  heart inspect FILE    what a file needs from outside
  heart prove FILE      its marked functions as Rust, ready for a proof (--out FILE)

WebAssembly
  heart build-wasm ENTRY -o FILE
  heart seal-wasm FILE FILE   (--max-pages 64; --profile harmonic-pod for a small program in Harmonic)

This computer
  heart setup           fetch the compiler, make heart known to your shell (--no-path), give .heart files their icon
  heart doctor          what is here and what is missing (--json)
  heart update          fetch the newest Heart
  heart remove          take Heart off this computer (--yes)
  heart version         everything about this version, as JSON

Everything else goes to the compiler: lint, map, show, pkg, bench, profile, rewrite, toolchain.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(sub) = args.get(1).map(String::as_str).filter(|sub| !["help", "--help", "-h"].contains(sub)) else {
        println!("Heart {HEART_VERSION}, a language for music and small WebAssembly programs\n{HEART_SITE_URL}\n\n{HELP}");
        return ExitCode::SUCCESS;
    };
    let rest = &args[2..];
    match sub {
        "version" => cmd_version(),
        "--version" | "-V" => {
            println!("heart {HEART_VERSION}");
            ExitCode::SUCCESS
        }
        "setup" => setup::setup(rest),
        "doctor" => setup::doctor(rest),
        "update" => setup::update(),
        "remove" => setup::remove(rest),
        "skill" => setup::skill(rest),
        "new" => start::command(rest),
        "beat" => cmd_beat(rest),
        "sonify" => cmd_sonify(rest),
        "inspect" => cmd_inspect(rest),
        "prove" => cmd_prove(rest),
        "test" => cmd_test(rest),
        "build-wasm" => cmd_build_wasm(rest),
        "seal-wasm" => cmd_seal_wasm(rest),
        verb if project::VERBS.contains(&verb) => project::command(verb, rest, &[]),
        other => {
            eprintln!("heart: there is no command \"{other}\". heart help lists them.");
            ExitCode::from(2)
        }
    }
}
