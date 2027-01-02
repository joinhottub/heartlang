<p align="center">
  <img src="assets/brand/heart-og-card.png" alt="Heart Language — Capability-typed, music-native systems & WebAssembly verified by Lean 4" width="100%" />
</p>

# Heart (`Heart by Hottub`)

**Open-source, capability-typed, music-native systems & WebAssembly language — maintained at [`github.com/joinhottub/heartlang`](https://github.com/joinhottub/heartlang) (`https://heart.hottub.tech`), surgically forked under MIT from [`anomalyco/blood`](https://github.com/anomalyco/blood) and paired with Hottub's LeanRust (Lean 4.35.0) kernel.**

- **Repository (PRs, Issues, RFCs):** [`https://github.com/joinhottub/heartlang`](https://github.com/joinhottub/heartlang)
- **Official Language & Music Site:** [`https://heart.hottub.tech`](https://heart.hottub.tech)
- **Open Community Boards, Field Reports & Soaks:** [`https://hottub.dev/communities/heart`](https://hottub.dev/communities/heart)
- **Social / Updates:** [`@buildinheart`](https://x.com/buildinheart) (`https://x.com/buildinheart`)
- **Contact / Maintainer Email:** `heartlang@hottub.email`
- **Contributing & Governance:** [`HEART_CONTRIBUTING.md`](HEART_CONTRIBUTING.md) · [`HEART_GOVERNANCE.md`](HEART_GOVERNANCE.md) · **License:** `MIT` (upstream Blood) / `MIT OR Apache-2.0` (Heart overlay)

> **Independence & Attribution:** Heart is an independent open-source MIT-licensed fork of `anomalyco/blood` (forked from `upstream/dev` @ `2407487`, preserving [`LICENSE`](LICENSE) verbatim and keeping `upstream` cleanly synced). Heart is not affiliated with or endorsed by Anomaly.

---

## Why "Heart" — and Why Music Is First-Class

1. **Circulation & Rhythm:** The heart keeps blood flowing calmly, safely, and rhythmically. In Hottub, **Heart** brings capability-typed effects (`needs`/`provide`), `caps: []` zero-ambient-I/O ceilings, ~0.2s incremental checks, and built-in offline DST (`--engine vm`, `std.Tape`) into Hottub's **Trust Envelope** — while **LeanRust (`1.100.1` + Lean 4.35.0)** remains Layer 0 for servers, storage (`HottubDB`), TLS (`HottubHTTP`), auth, payments, real-time Harmonic audio DSP threads, and DeckOS physical safety.
2. **Heartbeat = Musical Tempo, Pulse & Deterministic Composition:**
   - Exact rational musical time (`PPQN = 960` integer ticks — zero floating-point drift across macOS, Linux, Windows, and `wasm32`).
   - **Lean 4.35.0–certified musical & ear-safety kernels** ([`crates/heart-verified/`](crates/heart-verified/)): BPM (`20..=300`), time signatures, MIDI bounds (`0..=127`), polyphony cap (`<= 64` voices), **digital gain ceiling (`<= 0 dBFS` / `gain_bps <= 10_000`)**, exact 8-stem Solo/Mute bitmask algebra, and overflow-free PCM block budgets (`44.1 / 48 kHz`).
   - First-class capability-typed `heart.music.*` services ([`heart_workspace/pkg/heart_music/`](heart_workspace/pkg/heart_music/)) interoperable with upstream [`pkg/audio`](pkg/audio/README.md), `bloodmusic` (`5-stem / 20-instrument` sealed `wasm32` synthesis), Hottub FM, Hottub Groove, and Hottub Studio.
   - Optional deterministic **musical sonification** of `heart check` / `heart test` / `heart prove` outcomes into `heart-score/v1` JSON event receipts (zero ambient audio syscalls).

---

## Surgical Fork Layout (Zero Upstream Merge Conflicts)

Upstream compiler/std/pkg files remain untouched on `heart/main` so `git fetch upstream && git merge upstream/dev` stays clean:

| Path | Language | Role |
| --- | --- | --- |
| [`crates/heart-verified/`](crates/heart-verified/) | LeanRust (`#![no_std]`, Lean 4.35.0) | 10 mechanically proved Heart Wasm/caps, `surf://`, and music/stem/clock safety kernels (`0` third-party deps, `0 sorry`) |
| [`crates/heart-core/`](crates/heart-core/) | LeanRust (`#![no_std]` + `alloc`) | Zero-dep Heart music engine (`BeatClock`, Euclidean rhythms, scale/chord theory, stem mixer, BLAKE3 `heart-score/v1`), build/proof sonifier, Wasm sealing policy, and **`heart prove` → LeanRust/Lean 4 extractor** |
| [`crates/heart-cli/`](crates/heart-cli/) | LeanRust (`1.100.1`, `0` 3rd-party deps) | `heart` CLI (`version`, `check`, `test`, `build-wasm`, `beat`, `sonify`, `inspect`, `prove`) enforcing `-mno-simd128`, `64 KiB` stack, `<= 64` pages, and `caps: []` defaults |
| [`crates/heart-icons/`](crates/heart-icons/) | Rust (`0` 3rd-party deps) | Makes every icon file from the drawings in [`assets/icon/`](assets/icon/) and [`assets/brand/`](assets/brand/) (`.icns` for a Mac, PNG and SVG for Linux, `.ico` for browsers), the same bytes every time; `heart setup` tells the computer with them what `.heart` files are |
| [`heart_workspace/pkg/heart_music/`](heart_workspace/pkg/heart_music/) | Heart / Blood (`caps: []`) | Package `heart` (a fetched package may only hold names under its own): pure capability-typed musical clock, Euclidean heartbeat & scale quantizer, tested offline under `--engine vm`. Its `wasm32` `@export`s are in [`cartridges/heart_beat/`](heart_workspace/cartridges/heart_beat/) |
| [`heart_workspace/pkg/heart_hottub/`](heart_workspace/pkg/heart_hottub/) | Heart / Blood (`caps: []`) | Canonical Hottub Deck, FM, Groove, DB-Read, and Studio capability declarations |

---

## Quick Commands

> The `cargo` lines below need Hottub libraries that are not public yet. With the
> [downloaded `heart`](.github/README.md#get-heart) the same commands are `heart version`, `heart beat`, `heart prove` and
> `heart test`.

```sh
# 1. Inspect Heart version, upstream lineage, and Lean 4 certificate
cargo run -p heart-cli -- version

# 2. Generate a deterministic Euclidean heartbeat score (with BLAKE3 receipt)
cargo run -p heart-cli -- beat --bpm 96 --scale dorian --pulses 5 --steps 8

# 3. Extract @certified Heart functions into LeanRust for Lean 4.35.0 proving
cargo run -p heart-cli -- prove heart_workspace/pkg/heart_music/lib.blood --out /tmp/heart_certified.rs

# 4. Run offline Heart music & Hottub VM tests (caps: [], zero host I/O)
cd heart_workspace && blood test --engine vm

# 5. Sync cleanly with upstream anomalyco/blood
git fetch upstream && git log --oneline HEAD..upstream/dev
```

## Live `hottub.tech` (`HottubHTTP mod_wasm`, 2026-12-31)

- **Zero-Allocation `hottub.tech` App & Sealed Cartridge (`caps: []`, `@budget(max_heap_allocs: 0)`):** [`heart_workspace/pkg/heart_http/`](heart_workspace/pkg/heart_http/), [`heart_workspace/pkg/heart_hottub_tech/`](heart_workspace/pkg/heart_hottub_tech/), and [`heart_workspace/cartridges/heart_hottub_tech/heart_hottub_tech.sealed.wasm`](heart_workspace/cartridges/heart_hottub_tech/heart_hottub_tech.sealed.wasm) (`66,614 B` raw / `26,851 B` gzip, `4` initial pages / `256 KiB` total RAM including `128 KiB` static I/O slab, `0` host imports, `usesSimd128: false`, SHA-256 `34e2e9ff498bcff77a726fc7166f4265ada86f77e9f263ec59b48dbabde6baca`).
- **Lean 4.35.0 Formal Proofs (`crates/heart-tech-verified`):** `7` `@certified` kernels / `21` theorems (`14` substantive `SafeUnhackable` + typed, `0 sorry`, standard axioms only, `blake3:2a72e813377e8bc45af2ac3bc17a4d1eba6c21e55a02de953889ddd86de4c72f`), auto-extracted via `heart prove`.
- **Live on `https://hottub.tech` (`L252`):** `/heart` (`1.19 ms`), `/heart/?q=...` (live search results bridged into `HTRQ.body`), `/heart/pricing?searches=10000000` (`$4,248.75`), `/?engine=heart`, `/_heart/metrics`, and `/_heart/cartridge.wasm`.
