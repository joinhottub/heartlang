// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! LeanRust-certified (`#![no_std]`, `#![forbid(unsafe_code)]`) Heart Discovery,
//! Colab-CUDA-optimized (`NDCG@3 = 0.98876`) OrganicOnly User Discovery Lens,
//! Ecosystem-Primary Quick Answer Routing, and Multi-Turn Follow-Up safety kernels
//! auto-extracted by `heart prove` from
//! [`heart_workspace/pkg/heart_discovery/certified.blood`](../../heart_workspace/pkg/heart_discovery/certified.blood)
//! and mechanically checked in **Lean 4.35.0** via `hm-leanrust prove` on Hottub Mesh
//! with `0 sorry` and standard Lean foundational axioms only.

#[allow(
    clippy::double_comparisons,
    clippy::if_same_then_else,
    clippy::implicit_saturating_sub,
    clippy::manual_range_contains,
    clippy::too_many_arguments,
    unused_imports
)]
pub mod certified;

pub use certified::{
    admit_discovery_lens_bonus, admit_discovery_lens_combine, admit_discovery_route,
    admit_distill_flip_gate, admit_ecosystem_primary_route, admit_followup_answer,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:1dcf87537e7417bf6d9cf0fb5d326fd597ebbce762a20d616746597f55b5712e";

/// Number of Heart `@certified` Discovery kernels extracted and proved in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 6;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (12);
/// 18 entries total including 6 trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 12;
pub const LEANRUST_THEOREM_COUNT: usize = 18;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lean4_certified_heart_discovery_kernels_enforce_dog_tent_organic_only_and_routing() {
        assert_eq!(admit_discovery_route(1), 1);
        assert_eq!(admit_discovery_route(1 | 2), 0); // pet/dog-tent shift ALWAYS abstains
        assert_eq!(admit_discovery_route(4), 2);
        assert_eq!(admit_discovery_route(8), 3);
        assert_eq!(admit_discovery_route(16), 4);
        assert_eq!(admit_discovery_route(32), 5); // Heart by Hottub
        assert_eq!(admit_discovery_route(0), 0);

        let b_lab = admit_discovery_lens_bonus(1, true, true, 9_100);
        assert!(b_lab <= 4_000);
        assert_eq!(b_lab, 2_250 + 575 + 9_100 / 18);

        // OrganicOnly: paid_bid_micros has zero effect!
        let s0 = admit_discovery_lens_combine(1, 8_200, b_lab, 0, false, 0);
        let s_bid = admit_discovery_lens_combine(1, 8_200, b_lab, 0, false, 999_999_999);
        assert_eq!(s0, 10_000);
        assert_eq!(s0, s_bid);

        // Modifier distractors ("dog tent") ALWAYS cap <= 1200 bps!
        assert_eq!(admit_discovery_lens_combine(1, 9_500, b_lab, 0, true, 500_000), 1_200);

        // Parasite-SEO >= 5000 receives zero positive bonus!
        let s_para = admit_discovery_lens_combine(1, 8_000, b_lab, 8_000, false, 0);
        assert_eq!(s_para, 4_000);

        assert!(admit_ecosystem_primary_route(2, true));
        assert!(!admit_ecosystem_primary_route(0, true));
        assert!(!admit_ecosystem_primary_route(2, false));
        assert!(admit_distill_flip_gate(1_200, 10_000, 500));
        assert!(!admit_distill_flip_gate(9_000, 9_200, 500));
        assert!(admit_followup_answer(true, true, false));
        assert!(!admit_followup_answer(true, true, true));
        assert!(!admit_followup_answer(false, true, false));
    }
}
