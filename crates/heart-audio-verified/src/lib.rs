// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! LeanRust-certified (`#![no_std]`, `#![forbid(unsafe_code)]`) public
//! audio-engine policy, rational `PPQN = 960` MIDI clock sync, and ear-safe
//! unity mixer kernels auto-extracted by `heart prove` from
//! [`heart_workspace/pkg/heart_audio/lib.blood`](../../heart_workspace/pkg/heart_audio/lib.blood)
//! and mechanically checked in **Lean 4.35.0** via `hm-leanrust prove` on
//! Hottub Mesh with `0 sorry` and standard Lean foundational axioms only.
//!
//! Trade-secret boundary: zero proprietary Harmonic DSP stages, filter
//! coefficients, or real-time audio callback code appear here.

#[allow(
    clippy::if_same_then_else,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    unused_imports
)]
pub mod certified;

pub use certified::{
    admit_audio_audit_coalesce_budget, admit_audio_declick_ramp_bounds,
    admit_audio_ear_safe_mixer_channel, admit_audio_midi_clock_tempo,
    admit_audio_program_treatment, admit_audio_realtime_buffer_protection,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:0f13c04af2905362beeca6c0ba225a802bdcfd56ca41ebdf2ddd871f9c435dfc";

/// Number of Heart `@certified` audio kernels extracted and proved in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 6;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (12);
/// 18 entries total including 6 vacuous trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 12;
pub const LEANRUST_THEOREM_COUNT: usize = 18;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heart_audio_kernels_enforce_public_audio_policy_and_symbolic_music_bounds() {
        assert!(admit_audio_realtime_buffer_protection(true, 256, 256, 128, 4096));
        assert!(!admit_audio_realtime_buffer_protection(true, 256, 2048, 128, 4096));
        assert!(admit_audio_realtime_buffer_protection(false, 256, 2048, 128, 4096));

        assert!(admit_audio_declick_ramp_bounds(48_000, 288, 35));
        assert!(!admit_audio_declick_ramp_bounds(48_000, 12, 35));
        assert!(!admit_audio_declick_ramp_bounds(48_000, 288, 90));

        assert!(admit_audio_program_treatment(0, true, false, false, true));
        assert!(!admit_audio_program_treatment(0, true, false, false, false));
        assert!(admit_audio_program_treatment(1, true, true, false, false));
        assert!(admit_audio_program_treatment(0, false, false, true, false));

        assert!(admit_audio_midi_clock_tempo(240, 960, 40, 100));
        assert!(!admit_audio_midi_clock_tempo(240, 480, 40, 100));

        assert!(admit_audio_ear_safe_mixer_channel(10_000, false, false, false, true));
        assert!(!admit_audio_ear_safe_mixer_channel(10_001, false, false, false, true));
        assert!(!admit_audio_ear_safe_mixer_channel(8_000, false, true, false, true));
        assert!(admit_audio_ear_safe_mixer_channel(8_000, true, true, true, true));

        assert!(admit_audio_audit_coalesce_budget(350, 1000, 12));
        assert!(!admit_audio_audit_coalesce_budget(10, 1000, 0));
    }
}
