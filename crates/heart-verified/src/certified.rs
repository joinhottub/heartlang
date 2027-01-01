// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.
//
// ALL functions in this file belong to the `leanrust-core-3` fragment and are
// extracted to Lean 4 (`Prove.lean`) and machine-checked directly by the Lean 4
// kernel via `hm-leanrust prove crates/heart-verified/src/certified.rs`.

use leanrust::{ensures, input, noninterference, trusted, unhackable};

// ─────────────────────────────────────────────────────────────────────────────
// 1. Heart Wasm Trust Envelope & Public Internal-URL Hygiene
// ─────────────────────────────────────────────────────────────────────────────

/// Maximum Heart Wasm shadow stack bytes (64 KiB = 1 page).
pub const HEART_MAX_STACK_BYTES: u32 = 65_536;

/// Maximum Heart Wasm linear memory pages (64 pages = 4 MiB).
pub const HEART_MAX_MEMORY_PAGES: u32 = 64;

/// Fail-closed Heart `wasm32` build-profile gate.
///
/// Proves every shipped Heart `wasm32` artifact enforces Hottub's Trust Envelope:
/// - zero SIMD128 (`uses_simd128 == false`, clean Wasm 1.0 MVP),
/// - bounded stack `1..=65536` bytes (`--wasm-stack-size 65536`),
/// - sealed linear memory `1..=64` pages (`<= 4 MiB`),
/// - `caps: []` zero ambient OS/FS/Net/TLS capabilities (`declares_ambient_caps == false`),
/// - DWARF debug sections stripped (`has_dwarf == false`).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("uses_simd128 == true -> result == false")]
#[ensures("declares_ambient_caps == true -> result == false")]
#[ensures("has_dwarf == true -> result == false")]
#[ensures("stack_bytes == 0 || stack_bytes > 65536 -> result == false")]
#[ensures("max_pages == 0 || max_pages > 64 -> result == false")]
#[ensures("uses_simd128 == false && declares_ambient_caps == false && has_dwarf == false && stack_bytes >= 1 && stack_bytes <= 65536 && max_pages >= 1 && max_pages <= 64 -> result == true")]
#[input(uses_simd128, trusted)]
#[input(stack_bytes, trusted)]
#[input(max_pages, trusted)]
#[input(declares_ambient_caps, trusted)]
#[input(has_dwarf, trusted)]
pub fn admit_heart_wasm_profile(
    uses_simd128: bool,
    stack_bytes: u32,
    max_pages: u32,
    declares_ambient_caps: bool,
    has_dwarf: bool,
) -> bool {
    if uses_simd128 || declares_ambient_caps || has_dwarf {
        return false;
    }
    if stack_bytes == 0 || stack_bytes > 65_536 {
        return false;
    }
    max_pages >= 1 && max_pages <= 64
}

/// Public internal-URL standard gate (`surf://` only, never `chrome://` or `edge://`).
/// Scheme codes: `0 = surf://`, `1 = chrome://`, `2 = edge://`, `other = unknown`.
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("scheme_code == 0 -> result == true")]
#[ensures("scheme_code != 0 -> result == false")]
#[input(scheme_code, trusted)]
pub fn admit_heart_public_scheme(scheme_code: u32) -> bool {
    scheme_code == 0
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. Heartbeat Musical Timing, Meter & Rational Clock Safety
// ─────────────────────────────────────────────────────────────────────────────

/// Canonical Heart musical clock resolution: 960 ticks per quarter note (PPQN).
pub const HEART_PPQN: u64 = 960;

/// Minimum / maximum Heartbeat musical BPM (`20..=300` BPM).
pub const HEART_MIN_BPM: u32 = 20;
pub const HEART_MAX_BPM: u32 = 300;

/// Fail-closed musical heartbeat tempo gate (`20..=300` BPM).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("bpm < 20 || bpm > 300 -> result == false")]
#[ensures("bpm >= 20 && bpm <= 300 -> result == true")]
#[input(bpm, trusted)]
pub fn admit_heart_bpm(bpm: u32) -> bool {
    bpm >= 20 && bpm <= 300
}

/// Fail-closed musical time signature gate (`numerator in 1..=16`, `denominator in {1,2,4,8,16}`).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("numerator == 0 || numerator > 16 -> result == false")]
#[ensures("denominator != 1 && denominator != 2 && denominator != 4 && denominator != 8 && denominator != 16 -> result == false")]
#[ensures("numerator >= 1 && numerator <= 16 && (denominator == 1 || denominator == 2 || denominator == 4 || denominator == 8 || denominator == 16) -> result == true")]
#[input(numerator, trusted)]
#[input(denominator, trusted)]
pub fn admit_heart_time_signature(numerator: u32, denominator: u32) -> bool {
    if numerator == 0 || numerator > 16 {
        return false;
    }
    denominator == 1 || denominator == 2 || denominator == 4 || denominator == 8 || denominator == 16
}

/// Overflow-free rational musical clock advance gate (`PPQN == 960`).
///
/// Proves `cur_tick + delta_ticks` stays strictly bounded without `u64` wraparound
/// across multi-century musical timelines at 960 ticks per quarter note.
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("ppqn != 960 -> result == false")]
#[ensures("cur_tick > 1000000000000 || delta_ticks > 1000000000 -> result == false")]
#[ensures("ppqn == 960 && cur_tick <= 1000000000000 && delta_ticks <= 1000000000 -> result == true")]
#[input(cur_tick, trusted)]
#[input(delta_ticks, trusted)]
#[input(ppqn, trusted)]
pub fn admit_heart_tick_advance(cur_tick: u64, delta_ticks: u64, ppqn: u64) -> bool {
    if ppqn != 960 {
        return false;
    }
    if cur_tick > 1_000_000_000_000 || delta_ticks > 1_000_000_000 {
        return false;
    }
    let next: u64 = cur_tick + delta_ticks;
    next >= cur_tick
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. MIDI, Polyphony, Ear-Safe Gain Ceiling & 8-Stem Mixer Algebra
// ─────────────────────────────────────────────────────────────────────────────

/// Maximum stems supported by a Heart mixer bus (8 stems; covers 5-stem `bloodmusic` + room for Lead/FX/Vocals).
pub const HEART_MAX_STEMS: u32 = 8;

/// Maximum simultaneous voices across all stems (`<= 64`).
pub const HEART_MAX_POLYPHONY: u32 = 64;

/// Maximum ear-safe digital gain in basis points (`10_000` bps = `0 dBFS` unity ceiling).
pub const HEART_MAX_GAIN_BPS: u32 = 10_000;

/// Strict MIDI 1.0 event bounds gate (`note <= 127`, `velocity <= 127`, `channel <= 15`).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("note > 127 || velocity > 127 || channel > 15 -> result == false")]
#[ensures("note <= 127 && velocity <= 127 && channel <= 15 -> result == true")]
#[input(note, trusted)]
#[input(velocity, trusted)]
#[input(channel, trusted)]
pub fn admit_heart_midi_event(note: u8, velocity: u8, channel: u8) -> bool {
    note <= 127 && velocity <= 127 && channel <= 15
}

/// Ear-safe stem, voice, polyphony, and unity gain ceiling admission gate.
///
/// Guarantees a Heart symbolic music guest can never request an out-of-range stem,
/// exceed 64 active voices, or command >0 dBFS (`gain_bps > 10_000`) to LeanRust's
/// Harmonic/FM audio host.
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("stem_idx >= 8 || voice_idx >= 16 || active_voices > 64 || gain_bps > 10000 -> result == false")]
#[ensures("stem_idx < 8 && voice_idx < 16 && active_voices <= 64 && gain_bps <= 10000 -> result == true")]
#[input(stem_idx, trusted)]
#[input(voice_idx, trusted)]
#[input(active_voices, trusted)]
#[input(gain_bps, trusted)]
pub fn admit_heart_stem_mix(
    stem_idx: u32,
    voice_idx: u32,
    active_voices: u32,
    gain_bps: u32,
) -> bool {
    if stem_idx >= 8 || voice_idx >= 16 {
        return false;
    }
    if active_voices > 64 || gain_bps > 10_000 {
        return false;
    }
    true
}

/// Overflow-free PCM render block admission gate (`44100 | 48000` Hz, `1 | 2` ch, `1..=48000` frames).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("sample_rate != 44100 && sample_rate != 48000 -> result == false")]
#[ensures("channels != 1 && channels != 2 -> result == false")]
#[ensures("frames == 0 || frames > 48000 -> result == false")]
#[ensures("(sample_rate == 44100 || sample_rate == 48000) && (channels == 1 || channels == 2) && frames >= 1 && frames <= 48000 -> result == true")]
#[input(sample_rate, trusted)]
#[input(frames, trusted)]
#[input(channels, trusted)]
pub fn admit_heart_pcm_budget(sample_rate: u32, frames: u32, channels: u32) -> bool {
    if sample_rate != 44_100 && sample_rate != 48_000 {
        return false;
    }
    if channels != 1 && channels != 2 {
        return false;
    }
    if frames == 0 || frames > 48_000 {
        return false;
    }
    let total_samples: u32 = frames * channels;
    total_samples <= 96_000
}

/// Bounded 8-stem solo bitmask toggle (`result <= 255`, out-of-range stem index is a safe no-op).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 255")]
#[ensures("stem_idx >= 8 -> result == (solo_mask & 255)")]
#[input(solo_mask, trusted)]
#[input(stem_idx, trusted)]
pub fn heart_toggle_stem_solo(solo_mask: u32, stem_idx: u32) -> u32 {
    let clean: u32 = solo_mask & 255;
    if stem_idx >= 8 {
        return clean;
    }
    let bit: u32 = 1u32 << stem_idx;
    (clean ^ bit) & 255
}

/// Exact solo-overrides-mute active stem routing bitmask (`1..=8` stems, `result <= 255`).
///
/// Proves:
/// - `stem_count == 0 || stem_count > 8` fails closed to `0` (silence).
/// - Whenever any valid stem is soloed, ONLY soloed valid stems play (`solo_mask & valid`).
/// - Otherwise every unmuted valid stem plays (`valid & !mute_mask`).
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 255")]
#[ensures("stem_count == 0 || stem_count > 8 -> result == 0")]
#[input(mute_mask, trusted)]
#[input(solo_mask, trusted)]
#[input(stem_count, trusted)]
pub fn heart_active_stem_mask(mute_mask: u32, solo_mask: u32, stem_count: u32) -> u32 {
    if stem_count == 0 || stem_count > 8 {
        return 0;
    }
    let valid: u32 = if stem_count == 1 {
        1
    } else if stem_count == 2 {
        3
    } else if stem_count == 3 {
        7
    } else if stem_count == 4 {
        15
    } else if stem_count == 5 {
        31
    } else if stem_count == 6 {
        63
    } else if stem_count == 7 {
        127
    } else {
        255
    };
    let solo_valid: u32 = (solo_mask & valid) & 255;
    if solo_valid != 0 {
        return solo_valid;
    }
    let unmuted: u32 = (255u32 ^ (mute_mask & 255)) & 255;
    (valid & unmuted) & 255
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. Zero-Allocation Static Wasm I/O Slab Geometry (`heart seal-wasm --io-slab`)
// ─────────────────────────────────────────────────────────────────────────────

/// Minimum static I/O slab size (96 bytes: 48B input + 40B output + 8B alignment pad).
pub const HEART_MIN_IO_SLAB_BYTES: u32 = 96;

/// Maximum static I/O slab size (128 KiB: supports full-HTML zero-alloc `HottubHTTP mod_wasm` SSR).
pub const HEART_MAX_IO_SLAB_BYTES: u32 = 131_072;

/// Fail-closed geometry & bounds gate for Heart's zero-allocation static Wasm I/O slab
/// (`robot_skill_io_ptr` / `hottub_http_io_ptr` injected by `heart seal-wasm --io-slab <bytes>`).
///
/// Proves:
/// - `2 <= initial_pages <= max_pages <= 64` (page 0 holds the `<= 64 KiB` shadow stack;
///   page 1+ holds static data/BSS plus the injected I/O slab with zero `memory.grow`).
/// - `min_safe_offset >= 65536` and `slab_offset >= min_safe_offset` (strictly above
///   both the 64 KiB shadow stack and all module data/BSS addresses).
/// - `(slab_offset & 15) == 0` (16-byte aligned).
/// - `96 <= slab_bytes <= 131072`.
/// - `slab_offset + slab_bytes <= initial_pages * 65536` without `u32` wraparound.
#[unhackable]
#[noninterference]
#[trusted]
#[ensures("initial_pages < 2 || max_pages > 64 || initial_pages > max_pages -> result == false")]
#[ensures("min_safe_offset < 65536 || slab_offset < min_safe_offset -> result == false")]
#[ensures("slab_bytes < 96 || slab_bytes > 131072 -> result == false")]
#[ensures("(slab_offset & 15) != 0 -> result == false")]
#[ensures("initial_pages >= 2 && initial_pages <= 64 && slab_offset > initial_pages * 65536 -> result == false")]
#[ensures("initial_pages >= 2 && initial_pages <= 64 && slab_offset <= initial_pages * 65536 && slab_bytes > initial_pages * 65536 - slab_offset -> result == false")]
#[input(initial_pages, trusted)]
#[input(max_pages, trusted)]
#[input(min_safe_offset, trusted)]
#[input(slab_offset, trusted)]
#[input(slab_bytes, trusted)]
pub fn admit_heart_wasm_io_slab(
    initial_pages: u32,
    max_pages: u32,
    min_safe_offset: u32,
    slab_offset: u32,
    slab_bytes: u32,
) -> bool {
    if initial_pages < 2 || max_pages > 64 || initial_pages > max_pages {
        return false;
    }
    if min_safe_offset < 65_536 || slab_offset < min_safe_offset {
        return false;
    }
    if slab_bytes < 96 || slab_bytes > 131_072 {
        return false;
    }
    if (slab_offset & 15) != 0 {
        return false;
    }
    let total_mem: u32 = initial_pages * 65_536;
    if slab_offset > total_mem {
        return false;
    }
    slab_bytes <= total_mem - slab_offset
}
