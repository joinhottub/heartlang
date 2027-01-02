// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! # `heart-core`
//!
//! Zero-third-party-dependency, `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`
//! core engine for **Heart (`Heart by Hottub`)** — Hottub's surgical MIT fork of
//! `anomalyco/blood` paired with **LeanRust (Lean 4.35.0)** and first-class
//! deterministic musical timing, Euclidean rhythms, scale/chord theory, ear-safe
//! stem mixing, and build/proof sonification.

extern crate alloc;

pub mod music;
pub mod prove_bridge;
pub mod sonify;
pub mod toolchain;
pub mod wasm_slab;

pub use music::{
    build_chord_notes, euclidean_pattern, generate_euclidean_heartbeat_score, quantize_degree,
    BeatEvent, ChordQuality, HeartBeatScore, HeartStemMixer, ScaleKind,
};
pub use prove_bridge::{extract_certified_to_leanrust, ExtractedCertifiedFunction, ProveBridgeResult};
pub use sonify::{sonify_build_outcome, BuildOutcome};
pub use toolchain::{
    audit_heart_source, audit_and_seal_heart_wasm, heart_wasm_build_flags, HeartBuildProfile,
};
pub use wasm_slab::{
    append_pod_manifest_section, seal_heart_wasm_with_slab, HeartPodManifest, HeartWasmSlabOptions,
    HeartWasmSlabReceipt,
};

pub const HEART_VERSION: &str = "0.1.3";
pub const HEART_REPO_URL: &str = "https://github.com/joinhottub/heartlang";
pub const HEART_SITE_URL: &str = "https://heart.hottub.tech";
pub const HEART_COMMUNITY_URL: &str = "https://hottub.dev/communities/heart";
pub const HEART_UPSTREAM_REPO: &str = "https://github.com/anomalyco/blood";
pub const HEART_UPSTREAM_BRANCH: &str = "upstream/dev";
pub const HEART_UPSTREAM_COMMIT: &str = "2407487c00e821b97a0d0d2269ab15927cab4cf7";
pub const HEART_SCORE_SCHEMA: &str = "heart-score/v1";
