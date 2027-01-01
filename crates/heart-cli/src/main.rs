// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![forbid(unsafe_code)]

//! **`heart`** — Zero-third-party-dependency LeanRust toolchain CLI for **Heart
//! (`Heart by Hottub`)**, Hottub's surgical MIT fork of `anomalyco/blood` paired
//! with Lean 4.35.0 proofs and first-class deterministic music primitives.

mod home;
mod project;
mod setup;
mod start;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use heart_core::music::{generate_euclidean_heartbeat_score, ScaleKind};
use heart_core::prove_bridge::extract_certified_to_leanrust;
use heart_core::sonify::{sonify_build_outcome, BuildOutcome};
use heart_core::toolchain::{
    audit_and_seal_heart_wasm, audit_heart_source, heart_wasm_build_flags, HeartBuildProfile,
};
use heart_core::{
    HEART_COMMUNITY_URL, HEART_REPO_URL, HEART_SCORE_SCHEMA, HEART_SITE_URL,
    HEART_UPSTREAM_BRANCH, HEART_UPSTREAM_COMMIT, HEART_UPSTREAM_REPO, HEART_VERSION,
};
use heart_verified::{
    CERTIFICATE_FINGERPRINT, HEART_MAX_GAIN_BPS, HEART_MAX_MEMORY_PAGES, HEART_MAX_STACK_BYTES,
    HEART_PPQN, LEANRUST_KERNEL_COUNT, LEANRUST_SUBSTANTIVE_THEOREM_COUNT, LEAN_TOOLCHAIN,
};
use hottub_blood_core::{BloodNeedsSet, BloodTargetProfile};
use hottub_web_primitives::JsonValue;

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
        eprintln!("usage: heart seal-wasm <input.wasm> <output.sealed.wasm> [--max-pages 64]");
        return ExitCode::from(2);
    };
    let Some(out_path) = args.get(1) else {
        eprintln!("usage: heart seal-wasm <input.wasm> <output.sealed.wasm> [--max-pages 64]");
        return ExitCode::from(2);
    };
    let mut max_pages: u32 = HEART_MAX_MEMORY_PAGES;
    let mut i = 2;
    while i < args.len() {
        if args[i] == "--max-pages" && i + 1 < args.len() {
            max_pages = args[i + 1].parse().unwrap_or(max_pages);
            i += 2;
        } else {
            i += 1;
        }
    }
    let raw = match fs::read(Path::new(in_path)) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("heart seal-wasm: read `{in_path}` failed: {e}");
            return ExitCode::from(1);
        }
    };
    match audit_and_seal_heart_wasm(&raw, max_pages, None) {
        Ok((sealed, rep)) => {
            if let Err(e) = fs::write(Path::new(out_path), &sealed) {
                eprintln!("heart seal-wasm: write `{out_path}` failed: {e}");
                return ExitCode::from(1);
            }
            println!(
                "{{\"ok\":true,\"bytes\":{},\"initialPages\":{},\"maxPages\":{},\"sha256\":\"{}\"}}",
                rep.byte_len,
                rep.initial_memory_pages,
                rep.max_memory_pages.unwrap_or(max_pages),
                rep.sha256_hex
            );
            ExitCode::SUCCESS
        }
        Err(diags) => {
            for d in diags {
                eprintln!("heart seal-wasm refused [{}]: {}", d.code, d.message);
            }
            ExitCode::from(1)
        }
    }
}

const HELP: &str = "\
Begin
  heart new NAME        a small program with a rhythm and its tests
  heart check           read it for mistakes
  heart test            run its tests
  heart run             run it
  heart build           make a program of it (-o FILE, --release)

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
  heart seal-wasm FILE FILE   (--max-pages 64)

This computer
  heart setup           fetch the compiler and make heart known to your shell (--no-path)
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
