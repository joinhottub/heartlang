// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! LeanRust-certified (`#![no_std]`, `#![forbid(unsafe_code)]`) Trust Envelope
//! defaults, `surf://` URL hygiene, and formal musical heartbeat/tempo/MIDI/
//! polyphony/ear-safe-gain/stem-mixer/PCM-budget/rational-clock kernels for the
//! **Heart** programming language (`Heart by Hottub`).
//!
//! Every kernel in [`certified`] belongs to the `leanrust-core-3` fragment and
//! is mechanically checked directly by **Lean 4.35.0** via `hm-leanrust prove`
//! with `0 sorry` and standard Lean foundational axioms only.

pub mod certified;

pub use certified::{
    admit_heart_bpm, admit_heart_midi_event, admit_heart_pcm_budget, admit_heart_public_scheme,
    admit_heart_stem_mix, admit_heart_tick_advance, admit_heart_time_signature,
    admit_heart_wasm_profile, heart_active_stem_mask, heart_toggle_stem_solo, HEART_MAX_BPM,
    HEART_MAX_GAIN_BPS, HEART_MAX_MEMORY_PAGES, HEART_MAX_POLYPHONY, HEART_MAX_STACK_BYTES,
    HEART_MAX_STEMS, HEART_MIN_BPM, HEART_PPQN,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:18e2c1cc0124dbaa987df4ecbc874ab132790cea67a7d7d737b0a407631b1e06";

/// Number of LeanRust-certified kernels in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 10;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (20);
/// 30 entries total including vacuous trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 20;
pub const LEANRUST_THEOREM_COUNT: usize = 30;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_profile_and_scheme_gates_fail_closed() {
        assert!(admit_heart_wasm_profile(false, 65_536, 64, false, false));
        assert!(!admit_heart_wasm_profile(true, 65_536, 64, false, false));
        assert!(!admit_heart_wasm_profile(false, 1_048_576, 64, false, false));
        assert!(!admit_heart_wasm_profile(false, 65_536, 65, false, false));
        assert!(!admit_heart_wasm_profile(false, 65_536, 64, true, false));
        assert!(!admit_heart_wasm_profile(false, 65_536, 64, false, true));

        assert!(admit_heart_public_scheme(0));
        assert!(!admit_heart_public_scheme(1));
        assert!(!admit_heart_public_scheme(2));
    }

    #[test]
    fn musical_heartbeat_midi_ear_safe_gain_and_stem_mixer_hold() {
        assert!(admit_heart_bpm(96));
        assert!(admit_heart_bpm(20));
        assert!(admit_heart_bpm(300));
        assert!(!admit_heart_bpm(19));
        assert!(!admit_heart_bpm(301));

        assert!(admit_heart_time_signature(4, 4));
        assert!(admit_heart_time_signature(7, 8));
        assert!(!admit_heart_time_signature(0, 4));
        assert!(!admit_heart_time_signature(4, 3));

        assert!(admit_heart_tick_advance(0, 960, HEART_PPQN));
        assert!(!admit_heart_tick_advance(0, 960, 480));

        assert!(admit_heart_midi_event(60, 100, 0));
        assert!(!admit_heart_midi_event(128, 100, 0));
        assert!(!admit_heart_midi_event(60, 128, 0));
        assert!(!admit_heart_midi_event(60, 100, 16));

        // Ear-safe <= 0 dBFS gain ceiling & <= 64 voices
        assert!(admit_heart_stem_mix(0, 0, 20, 10_000));
        assert!(!admit_heart_stem_mix(0, 0, 20, 10_001));
        assert!(!admit_heart_stem_mix(0, 0, 65, 8_000));
        assert!(!admit_heart_stem_mix(8, 0, 4, 8_000));

        assert!(admit_heart_pcm_budget(48_000, 1024, 2));
        assert!(!admit_heart_pcm_budget(96_000, 1024, 2));
        assert!(!admit_heart_pcm_budget(48_000, 0, 2));
        assert!(!admit_heart_pcm_budget(48_000, 48_001, 2));

        // 5-stem mixer solo/mute algebra (matches bloodmusic 5-stem convention!)
        assert_eq!(heart_active_stem_mask(0, 0, 5), 0b1_1111);
        assert_eq!(heart_active_stem_mask(0b0_0010, 0, 5), 0b1_1101);
        let solo = heart_toggle_stem_solo(0, 2);
        assert_eq!(solo, 0b0_0100);
        assert_eq!(heart_active_stem_mask(0b1_1111, solo, 5), 0b0_0100);
        assert_eq!(heart_toggle_stem_solo(solo, 2), 0);
        assert_eq!(heart_active_stem_mask(0, 0, 0), 0);
        assert_eq!(heart_active_stem_mask(0, 0, 9), 0);
    }
}
