// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

#![no_std]
#![forbid(unsafe_code)]

//! LeanRust-certified (`#![no_std]`, `#![forbid(unsafe_code)]`) `hottub.tech` route,
//! scope, SafeSearch, canonical pricing, OrganicOnly noninterference, and URL-scheme
//! kernels auto-extracted by `heart prove` directly from
//! [`heart_workspace/pkg/heart_hottub_tech/certified.blood`](../../heart_workspace/pkg/heart_hottub_tech/certified.blood)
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
    admit_tech_organic_isolation, admit_tech_route_method, admit_tech_safe_level,
    admit_tech_scope_code, admit_tech_search_count, admit_tech_url_scheme_code,
    compute_tech_pricing_total_cents,
};

/// Lean 4 toolchain version that certified the committed proof artifacts.
pub const LEAN_TOOLCHAIN: &str = "Lean 4.35.0";

/// LeanRust verification fragment certified for all kernels in [`certified`].
pub const LEANRUST_FRAGMENT: &str = "leanrust-core-3";

/// BLAKE3 fingerprint of the committed LeanRust certificate (`certificate.json`).
pub const CERTIFICATE_FINGERPRINT: &str =
    "blake3:2a72e813377e8bc45af2ac3bc17a4d1eba6c21e55a02de953889ddd86de4c72f";

/// Number of Heart `@certified` `hottub.tech` kernels extracted and proved in [`certified`].
pub const LEANRUST_KERNEL_COUNT: usize = 7;

/// Number of substantive (`SafeUnhackable` + `typed`) theorems in `Prove.lean` (14);
/// 21 entries total including 7 trusted-input noninterference checks.
pub const LEANRUST_SUBSTANTIVE_THEOREM_COUNT: usize = 14;
pub const LEANRUST_THEOREM_COUNT: usize = 21;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heart_prove_extracted_tech_kernels_match_canonical_policy() {
        assert!(admit_tech_route_method(1, true));
        assert!(admit_tech_route_method(15, true));
        assert!(!admit_tech_route_method(0, true));
        assert!(!admit_tech_route_method(16, true));
        assert!(!admit_tech_route_method(5, false));

        assert!(admit_tech_scope_code(0));
        assert!(admit_tech_scope_code(8));
        assert!(!admit_tech_scope_code(9));

        assert!(admit_tech_safe_level(0));
        assert!(admit_tech_safe_level(2));
        assert!(!admit_tech_safe_level(3));

        assert!(admit_tech_search_count(1_000_000_000));
        assert!(!admit_tech_search_count(1_000_000_001));

        assert_eq!(compute_tech_pricing_total_cents(0), 0);
        assert_eq!(compute_tech_pricing_total_cents(2_500), 0);
        assert_eq!(compute_tech_pricing_total_cents(50_000), 2_375);
        assert_eq!(compute_tech_pricing_total_cents(200_000), 9_875);
        assert_eq!(compute_tech_pricing_total_cents(1_000_000), 49_875);
        assert_eq!(compute_tech_pricing_total_cents(10_000_000), 424_875);
        assert_eq!(compute_tech_pricing_total_cents(1_000_000_000), 35_074_875);
        assert_eq!(compute_tech_pricing_total_cents(1_000_000_001), 0);

        assert_eq!(admit_tech_organic_isolation(9_200, 0), 9_200);
        assert_eq!(admit_tech_organic_isolation(9_200, u64::MAX), 9_200);
        assert_eq!(admit_tech_organic_isolation(12_345, 500), 10_000);

        assert!(admit_tech_url_scheme_code(1));
        assert!(admit_tech_url_scheme_code(4));
        assert!(!admit_tech_url_scheme_code(0));
        assert!(!admit_tech_url_scheme_code(5));
    }
}
