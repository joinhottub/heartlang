# Contributing to Heart (`joinhottub/heartlang`)

Welcome! **Heart** is an open-source programming language maintained at **[`github.com/joinhottub/heartlang`](https://github.com/joinhottub/heartlang)** with official docs and interactive playground at **[`heart.hottub.tech`](https://heart.hottub.tech)** and open community discussions + recurring Soaks at **[`hottub.dev/communities/heart`](https://hottub.dev/communities/heart)**.

Contributions of all sizes — bug reports, music/DSP examples, `caps: []` packages, Lean 4 proofs, documentation improvements, and compiler fixes — are warmly welcome. *No social résumé required.*

## Licensing & Contribution Terms

- **Upstream Blood files (`compiler/`, `std/`, `pkg/`):** Licensed under the **MIT License** (see [`LICENSE`](LICENSE)).
- **Heart overlay files (`crates/`, `heart_workspace/`, `HEART*.md`):** Dual-licensed under **`MIT OR Apache-2.0`** (at your option).
- **Heart's logo and icons (`assets/brand/`, `assets/icon/`):** The same two licenses. They don't make the name and the logo anybody else's mark; [`NOTICE`](NOTICE) says what that means. The photograph of Pluto is NASA's.
- Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `joinhottub/heartlang` is licensed under **`MIT OR Apache-2.0`** without any additional terms or conditions (matching the Rust and Apache-2.0/MIT ecosystem norm — no heavy CLA required).

## Surgical Fork Hygiene (Keep Upstream Sync Clean)

Heart tracks upstream [`anomalyco/blood`](https://github.com/anomalyco/blood) (`upstream/dev`) via a clean overlay model:
- Put Heart-specific Rust/LeanRust crates under `crates/` and Heart standard packages under `heart_workspace/`.
- If you find a general bug in the upstream Blood compiler or `std`, please also consider opening a minimal repro upstream at `https://github.com/anomalyco/blood/issues` (our community threads include a one-click repro exporter) so both ecosystems benefit!

## Engineering & Safety Standards for Pull Requests

1. **Zero-unsafe, zero-third-party-dep core (`crates/`):** All crates in `Cargo.toml` target Rust `1.100.1`, enforce `#![forbid(unsafe_code)]`, and keep `Cargo.lock` free of third-party crates (`0` third-party deps).
2. **Lean 4.35.0 proofs (`crates/heart-verified`):** Any change to `crates/heart-verified/src/certified.rs` must be re-certified with zero `sorry` and standard Lean foundational axioms only (`Prove.lean`, `certificate.json`, `CERTIFICATE.txt` committed alongside the change).
3. **`caps: []` & Ear Safety (`heart_workspace/pkg/heart_music`):** Music and standard library packages declare `caps: []` (zero ambient FS/Net/Clock/FFI), enforce `<= 0 dBFS` (`gain_bps <= 10_000`), and pass offline tests via `blood test --engine vm`.
4. **Public internal URLs:** Always use `surf://` (never `chrome://`).

## Running Checks Before Opening a PR

The `cargo` lines need Hottub libraries that are not public yet, so they only work inside Hottub for now. Everybody else runs
`cd heart_workspace && heart test` with the [downloaded `heart`](.github/README.md#get-heart).

```sh
# 1. Verify Heart LeanRust crates (zero unsafe, zero 3rd-party deps)
cargo test --workspace

# 2. Verify Heart music & Hottub packages offline (caps: [])
(cd heart_workspace && blood test --engine vm)

# 3. Smoke-test the Heart CLI
cargo run -p heart-cli -- version
cargo run -p heart-cli -- beat --bpm 96 --scale dorian --pulses 5 --steps 8
cargo run -p heart-cli -- prove heart_workspace/pkg/heart_music/lib.blood

# 4. After changing a drawing in assets/: make the icon files again (`check` only looks)
cargo run -p heart-icons
```

## Where to Talk

- **Bugs, PRs & RFCs:** [`github.com/joinhottub/heartlang/issues`](https://github.com/joinhottub/heartlang/issues)
- **Open-web discussions, Field Reports & bi-weekly Soaks:** [`https://hottub.dev/communities/heart`](https://hottub.dev/communities/heart)
- **Updates & Community Highlights:** [`@buildinheart`](https://x.com/buildinheart)
- **Direct Maintainer & Security Contact:** `heartlang@hottub.email`
- **Code of Conduct:** Kindness, technical honesty, and zero harassment (aligned with [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) and Hottub's Manners floor).
