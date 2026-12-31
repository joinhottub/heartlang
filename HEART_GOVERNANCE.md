# Heart Open-Source Governance & Upstream Policy (`joinhottub/heartlang`)

- **Repository:** `https://github.com/joinhottub/heartlang`
- **Official Site:** `https://heart.hottub.tech`
- **Community Boards & Soaks:** `https://hottub.dev/communities/heart`
- **License:** MIT (upstream Blood) / `MIT OR Apache-2.0` (Heart overlay)

## Stewardship Principles

1. **Permanently Open Source:** Heart's language specification, compiler overlay, standard music & capability packages (`heart_music`, `heart_hottub`), Lean 4 verified kernels (`heart-verified`), and CLI (`heart-cli`) remain open source with zero lock-in.
2. **Respectful Upstream Citizenship:** Heart preserves Anomaly's MIT [`LICENSE`](LICENSE) and [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) verbatim, keeps an `upstream` git remote pointing to `https://github.com/anomalyco/blood`, never claims official affiliation with Anomaly, and encourages upstreaming compiler bug fixes.
3. **Two-Tier Trust Envelope:**
   - **Layer 0 (Production Security / Real-Time Audio DSP / Physical Safety):** Verified LeanRust (`1.100.1` + Lean 4.35.0).
   - **Layer 1 (Heart Guests, Music Synthesis, Offline DST & Interactive Cartridges):** `caps: []` sandboxed `wasm32` (`-mno-simd128`, `64 KiB` stack, `<= 64` pages) and offline `--engine vm` verification, with `@certified` kernels mechanically proved via Lean 4.
4. **Contributor Recognition Without Karma Leaderboards:** Contributors are credited in commit history, release notes, and structured Field Reports — never ranked by person scores.
