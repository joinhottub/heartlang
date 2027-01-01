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

#[allow(clippy::manual_range_contains)]
pub mod certified;

pub use certified::{
    admit_heart_bpm, admit_heart_midi_event, admit_heart_pcm_budget, admit_heart_public_scheme,
    admit_heart_stem_mix, admit_heart_tick_advance, admit_heart_time_signature,
    admit_heart_wasm_io_slab, admit_heart_wasm_profile, heart_active_stem_mask,
    heart_toggle_stem_solo, HEART_MAX_BPM, HEART_MAX_GAIN_BPS, HEART_MAX_IO_SLAB_BYTES,
    HEART_MAX_MEMORY_PAGES, HEART_MAX_POLYPHONY, HEART_MAX_STACK_BYTES, HEART_MAX_STEMS,
    HEART_MIN_BPM, HEART_MIN_IO_SLAB_BYTES, HEART_PPQN,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:5dfcebea2e6d0900d45366f05dbf9e2dae8482327e256da09e67347c2e8040ed";

/// Number of LeanRust-certified kernels in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 11;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (22);
/// 33 entries total including vacuous trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 22;
pub const LEANRUST_THEOREM_COUNT: usize = 33;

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

    #[test]
    fn wasm_static_io_slab_bounds_fail_closed() {
        // Valid 128-byte 16-byte-aligned slab at 0x12000 (73,728) inside 2 initial pages (131,072B).
        assert!(admit_heart_wasm_io_slab(2, 32, 68_368, 73_728, 128));
        // Refuse < 2 initial pages (would overlap 64 KiB stack).
        assert!(!admit_heart_wasm_io_slab(1, 32, 65_536, 65_536, 128));
        // Refuse max_pages > 64 or max_pages < initial_pages.
        assert!(!admit_heart_wasm_io_slab(2, 65, 68_368, 73_728, 128));
        assert!(!admit_heart_wasm_io_slab(4, 2, 68_368, 73_728, 128));
        // Refuse slab below stack or below min_safe_offset.
        assert!(!admit_heart_wasm_io_slab(2, 32, 68_368, 65_520, 128));
        assert!(!admit_heart_wasm_io_slab(2, 32, 68_368, 68_000, 128));
        // Refuse unaligned slab offset.
        assert!(!admit_heart_wasm_io_slab(2, 32, 68_368, 73_732, 128));
        // Valid 128 KiB HTTP SSR slab at 0x12000 (73,728) inside 4 initial pages (262,144B).
        assert!(admit_heart_wasm_io_slab(4, 32, 68_368, 73_728, 131_072));
        // Refuse slab size out of bounds (96..=131072).
        assert!(!admit_heart_wasm_io_slab(2, 32, 68_368, 73_728, 64));
        assert!(!admit_heart_wasm_io_slab(4, 32, 68_368, 73_728, 131_073));
        // Refuse slab overflowing initial mapped memory (2 * 65536 = 131072).
        assert!(!admit_heart_wasm_io_slab(2, 32, 68_368, 131_008, 128));
    }
}
