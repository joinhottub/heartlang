// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Heart Trust Envelope build defaults (`-mno-simd128`, `64 KiB` stack, sealed
//! `<= 64` pages, `caps: []`, `surf://`-only) bridged onto `hottub-blood-core`
//! and mechanically guarded by `heart-verified`.

extern crate alloc;

use alloc::vec::Vec;
use heart_verified::{admit_heart_wasm_profile, HEART_MAX_MEMORY_PAGES, HEART_MAX_STACK_BYTES};
use hottub_blood_core::{
    audit_blood_wasm, inspect_blood_source, seal_blood_wasm_memory_max, BloodBridgePolicy,
    BloodNeedsSet, BloodTargetProfile, BloodWasmAuditReport, Diagnostic, NeedsAuditReport,
};

/// Canonical Heart `wasm32` build profile enforced by `heart build-wasm`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeartBuildProfile {
    pub uses_simd128: bool,
    pub stack_bytes: u32,
    pub max_pages: u32,
    pub declares_ambient_caps: bool,
    pub has_dwarf: bool,
}

impl HeartBuildProfile {
    pub const fn canonical_wasm_mvp() -> Self {
        Self {
            uses_simd128: false,
            stack_bytes: HEART_MAX_STACK_BYTES,
            max_pages: HEART_MAX_MEMORY_PAGES,
            declares_ambient_caps: false,
            has_dwarf: false,
        }
    }

    pub fn is_admitted(self) -> bool {
        admit_heart_wasm_profile(
            self.uses_simd128,
            self.stack_bytes,
            self.max_pages,
            self.declares_ambient_caps,
            self.has_dwarf,
        )
    }
}

/// Canonical compiler environment & CLI arguments for `heart build-wasm`.
pub fn heart_wasm_build_flags() -> (&'static str, &'static [&'static str]) {
    (
        "-mno-simd128",
        &[
            "build",
            "--opt",
            "z",
            "--emit",
            "cdylib",
            "--target",
            "wasm32-unknown-unknown",
            "--wasm-stack-size",
            "65536",
        ],
    )
}

/// Advisory source-level inspection under Heart's strict `caps: []` & `surf://` rules.
pub fn audit_heart_source(
    source: &str,
    package_manifest: Option<&str>,
    target: BloodTargetProfile,
    granted: BloodNeedsSet,
) -> NeedsAuditReport {
    inspect_blood_source(source, package_manifest, target, granted, true)
}

/// Seal a compiled Heart `.wasm` binary to `<= max_pages` (capped at `64`) and
/// audit every host import & proposal fail-closed via `HottubWasm`.
pub fn audit_and_seal_heart_wasm(
    raw_wasm: &[u8],
    max_pages: u32,
    entry_override: Option<&str>,
) -> Result<(Vec<u8>, BloodWasmAuditReport), Vec<Diagnostic>> {
    let clamped_pages = max_pages.clamp(1, HEART_MAX_MEMORY_PAGES);
    let sealed = seal_blood_wasm_memory_max(raw_wasm, clamped_pages)?;
    let mut policy = BloodBridgePolicy::pure_default();
    policy.max_memory_pages = clamped_pages;
    let report = audit_blood_wasm(&sealed, entry_override, &policy)?;
    Ok((sealed, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::{
        euclidean_pattern, generate_euclidean_heartbeat_score, HeartStemMixer, ScaleKind,
    };
    use crate::prove_bridge::extract_certified_to_leanrust;
    use crate::sonify::{sonify_build_outcome, BuildOutcome};

    #[test]
    fn canonical_profile_music_sonify_and_prove_bridge_all_work() {
        assert!(HeartBuildProfile::canonical_wasm_mvp().is_admitted());

        // Euclidean 5/8 cinquillo
        let pat = euclidean_pattern(5, 8);
        assert_eq!(pat.len(), 8);
        assert_eq!(pat.iter().filter(|&&b| b).count(), 5);

        // Deterministic score & BLAKE3 digest
        let s1 = generate_euclidean_heartbeat_score("Warm Heartbeat", 96, 62, ScaleKind::Dorian, 5, 8, 2)
            .expect("generate score");
        let s2 = generate_euclidean_heartbeat_score("Warm Heartbeat", 96, 62, ScaleKind::Dorian, 5, 8, 2)
            .expect("generate score");
        assert_eq!(s1.score_digest, s2.score_digest);
        assert!(s1.score_digest.starts_with("blake3:"));
        assert!(s1.to_json_value().to_json_string().contains("heart-score/v1"));

        // Stem mixer ear-safe gain ceiling (<= 0 dBFS)
        let mut mixer = HeartStemMixer::five_stem_default();
        assert!(mixer.set_stem_gain_bps(0, 10_000).is_ok());
        assert!(mixer.set_stem_gain_bps(0, 10_001).is_err());
        mixer.toggle_solo(2);
        assert_eq!(mixer.active_mask(), 0b0_0100);

        // Build outcome sonification
        let chime = sonify_build_outcome(BuildOutcome::Certified);
        assert_eq!(chime.events.len(), 5);
        assert_eq!(chime.bpm, 96);

        // Heart @certified -> LeanRust extractor bridge
        let heart_src = r#"
namespace heart.demo
@certified
@ensures("bpm < 20 || bpm > 300 -> result == false")
@ensures("bpm >= 20 && bpm <= 300 -> result == true")
pub fn check_tempo(bpm: u32) -> bool {
    bpm >= 20 && bpm <= 300
}
"#;
        let extracted = extract_certified_to_leanrust(heart_src).expect("extract @certified");
        assert_eq!(extracted.functions.len(), 1);
        assert!(extracted.emitted_leanrust_rs.contains("#[unhackable]"));
        assert!(extracted.emitted_leanrust_rs.contains("#[input(bpm, trusted)]"));
    }
}
