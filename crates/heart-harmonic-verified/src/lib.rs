// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! LeanRust-certified (`#![no_std]`, `#![forbid(unsafe_code)]`) Harmonic by Hottub
//! browser policy, WebUI ABI, Public Internal-URL (`surf://`), and `surf://pods`
//! sandbox kernels auto-extracted by `heart prove` from
//! [`heart_workspace/pkg/heart_harmonic/lib.blood`](../../heart_workspace/pkg/heart_harmonic/lib.blood)
//! and mechanically checked in **Lean 4.35.0** via `hm-leanrust prove` on Hottub Mesh
//! with `0 sorry` and standard Lean foundational axioms only.

#[allow(
    clippy::if_same_then_else,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    unused_imports
)]
pub mod certified;

pub use certified::{
    admit_harmonic_download_action, admit_harmonic_heart_pod_seal, admit_harmonic_pod_sandbox,
    admit_harmonic_private_mode, admit_harmonic_public_url_scheme, admit_harmonic_reading_budget,
    admit_harmonic_slug_bounds, admit_harmonic_smooth_reveal, admit_harmonic_sponsored_row,
    admit_harmonic_tab_compress, admit_harmonic_tracker_strip_budget, admit_harmonic_webui_frame,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:2d5f811486bb5130a4af05a9add6527bb30d92edc202565d79d38f72cb0c5dce";

/// Number of Heart `@certified` Harmonic kernels extracted and proved in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 12;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (24);
/// 36 entries total including 12 vacuous trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 24;
pub const LEANRUST_THEOREM_COUNT: usize = 36;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heart_prove_extracted_harmonic_kernels_enforce_browser_webui_and_pod_invariants() {
        assert!(admit_harmonic_public_url_scheme(1, false, false));
        assert!(!admit_harmonic_public_url_scheme(1, true, false));
        assert!(!admit_harmonic_public_url_scheme(2, false, true));
        assert!(!admit_harmonic_public_url_scheme(0, false, false));

        assert!(admit_harmonic_webui_frame(256, 2_097_152));
        assert!(!admit_harmonic_webui_frame(0, 2_097_152));
        assert!(!admit_harmonic_webui_frame(5_000_000, 5_000_000));

        assert!(admit_harmonic_pod_sandbox(0, true, true, true, false, 16, 4_096));
        assert!(!admit_harmonic_pod_sandbox(1, true, true, true, false, 16, 4_096));
        assert!(!admit_harmonic_pod_sandbox(0, true, true, true, true, 16, 4_096));
        assert!(!admit_harmonic_pod_sandbox(0, true, true, true, false, 65, 4_096));

        assert!(admit_harmonic_sponsored_row(false, false, false, 3, true, true, true, 0));
        assert!(!admit_harmonic_sponsored_row(true, false, false, 3, true, true, true, 0));
        assert!(!admit_harmonic_sponsored_row(false, true, false, 3, true, true, true, 0));

        assert!(admit_harmonic_tab_compress(4, 5, 2, true, true));
        assert!(!admit_harmonic_tab_compress(4, 5, 5, true, true));
        assert!(!admit_harmonic_tab_compress(1, 5, 2, false, true));

        assert!(admit_harmonic_download_action(2, 0, true, false, true, false, false));
        assert!(!admit_harmonic_download_action(2, 0, true, false, true, false, true));
        assert!(!admit_harmonic_download_action(0, 5, false, false, false, false, false));

        assert!(admit_harmonic_private_mode(true, false, false, false, false));
        assert!(!admit_harmonic_private_mode(true, true, false, false, false));
        assert!(!admit_harmonic_private_mode(true, false, false, true, false));

        assert!(admit_harmonic_smooth_reveal(true, false, true, 180, 3));
        assert!(!admit_harmonic_smooth_reveal(true, false, true, 240, 3));
        assert!(!admit_harmonic_smooth_reveal(true, true, false, 100, 3));

        assert!(admit_harmonic_reading_budget(0, 220, 0));
        assert!(!admit_harmonic_reading_budget(0, 220, 1));
        assert!(admit_harmonic_reading_budget(440, 220, 2));
        assert!(!admit_harmonic_reading_budget(440, 220, 0));

        assert!(admit_harmonic_tracker_strip_budget(4, 2, 28, 60));
        assert!(!admit_harmonic_tracker_strip_budget(4, 5, 28, 60));
        assert!(!admit_harmonic_tracker_strip_budget(4, 1, 61, 60));

        assert!(admit_harmonic_slug_bounds(24, 18, 128, false));
        assert!(!admit_harmonic_slug_bounds(24, 18, 128, true));

        assert!(admit_harmonic_heart_pod_seal(2884, 65_536, 3, 16, 0, false, true));
        assert!(!admit_harmonic_heart_pod_seal(2884, 65_536, 3, 16, 1, false, true));
    }
}
