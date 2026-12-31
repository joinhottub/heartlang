// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Deterministic, integer-only (`PPQN = 960`) musical theory, Euclidean heartbeat
//! rhythm generation, scale-locked quantization, ear-safe 8-stem mixer routing,
//! and BLAKE3-sealed `heart-score/v1` event scores backed by Lean 4.35.0 kernels
//! in `heart-verified`.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use heart_verified::{
    admit_heart_bpm, admit_heart_midi_event, admit_heart_stem_mix, admit_heart_tick_advance,
    admit_heart_time_signature, heart_active_stem_mask, heart_toggle_stem_solo, HEART_MAX_GAIN_BPS,
    HEART_PPQN,
};
use hottub_seal_core::{blake3, hex_encode};
use hottub_web_primitives::JsonValue;

use crate::HEART_SCORE_SCHEMA;

/// Musical modes and scales aligned with Hottub Groove & `bloodmusic` compositions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScaleKind {
    Major,
    NaturalMinor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    PentatonicMinor,
    Blues,
}

impl ScaleKind {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::NaturalMinor => "minor",
            Self::Dorian => "dorian",
            Self::Phrygian => "phrygian",
            Self::Lydian => "lydian",
            Self::Mixolydian => "mixolydian",
            Self::PentatonicMinor => "pentatonic-minor",
            Self::Blues => "blues",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "major" | "ionian" => Some(Self::Major),
            "minor" | "natural-minor" | "aeolian" => Some(Self::NaturalMinor),
            "dorian" => Some(Self::Dorian),
            "phrygian" => Some(Self::Phrygian),
            "lydian" => Some(Self::Lydian),
            "mixolydian" => Some(Self::Mixolydian),
            "pentatonic" | "pentatonic-minor" => Some(Self::PentatonicMinor),
            "blues" => Some(Self::Blues),
            _ => None,
        }
    }

    pub const fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Self::PentatonicMinor => &[0, 3, 5, 7, 10],
            Self::Blues => &[0, 3, 5, 6, 7, 10],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Sus2,
    Sus4,
    Maj7,
    Min7,
    Maj9,
}

impl ChordQuality {
    pub const fn offsets(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 4, 7],
            Self::Minor => &[0, 3, 7],
            Self::Sus2 => &[0, 2, 7],
            Self::Sus4 => &[0, 5, 7],
            Self::Maj7 => &[0, 4, 7, 11],
            Self::Min7 => &[0, 3, 7, 10],
            Self::Maj9 => &[0, 4, 7, 11, 14],
        }
    }
}

/// Quantize a 0-based scale degree (supporting multi-octave degrees) to a Lean 4–verified MIDI note (`0..=127`).
pub fn quantize_degree(root_midi: u8, scale: ScaleKind, degree: u8) -> Option<u8> {
    let ivs = scale.intervals();
    let len = ivs.len() as u16;
    let octave = u16::from(degree) / len;
    let idx = (u16::from(degree) % len) as usize;
    let note = u16::from(root_midi)
        .saturating_add(octave.saturating_mul(12))
        .saturating_add(u16::from(ivs[idx]));
    if note > 127 {
        return None;
    }
    let n = note as u8;
    if admit_heart_midi_event(n, 100, 0) {
        Some(n)
    } else {
        None
    }
}

/// Build Lean 4–verified MIDI chord notes above `root_midi`.
pub fn build_chord_notes(root_midi: u8, quality: ChordQuality) -> Vec<u8> {
    let mut notes = Vec::new();
    for &off in quality.offsets() {
        let cand = u16::from(root_midi) + u16::from(off);
        if cand <= 127 && admit_heart_midi_event(cand as u8, 96, 0) {
            notes.push(cand as u8);
        }
    }
    notes
}

/// Pure-integer Bjorklund Euclidean rhythm generator (`pulses` evenly distributed across `steps`).
///
/// Examples:
/// - `euclidean_pattern(5, 8)` -> `[true, false, true, true, false, true, true, false]` (Cuban cinquillo)
/// - `euclidean_pattern(3, 8)` -> `[true, false, false, true, false, false, true, false]` (Tresillo)
pub fn euclidean_pattern(pulses: usize, steps: usize) -> Vec<bool> {
    if steps == 0 {
        return Vec::new();
    }
    let k = pulses.min(steps);
    if k == 0 {
        return vec![false; steps];
    }
    if k == steps {
        return vec![true; steps];
    }
    let mut groups: Vec<Vec<bool>> = Vec::with_capacity(steps);
    for _ in 0..k {
        groups.push(vec![true]);
    }
    for _ in k..steps {
        groups.push(vec![false]);
    }
    let mut count_left = k;
    let mut count_right = steps - k;
    while count_right > 1 {
        let min_count = count_left.min(count_right);
        for i in 0..min_count {
            if let Some(tail) = groups.pop() {
                groups[i].extend_from_slice(&tail);
            }
        }
        let next_left = min_count;
        let next_right = count_left.abs_diff(count_right);
        if count_left > count_right {
            // Remaining left groups become the new right remainder.
            count_left = next_left;
            count_right = next_right;
        } else {
            count_left = next_left;
            count_right = next_right;
        }
        if count_left == 0 || count_right == 0 {
            break;
        }
    }
    let mut out = Vec::with_capacity(steps);
    for g in groups {
        out.extend_from_slice(&g);
    }
    out.truncate(steps);
    out
}

/// Verified 8-stem mixer state (5 stems by default matching `bloodmusic` Drums/Bass/Strings/Piano/Wood).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartStemMixer {
    pub stem_count: u32,
    pub mute_mask: u32,
    pub solo_mask: u32,
    pub stem_gain_bps: [u32; 8],
}

impl HeartStemMixer {
    pub fn five_stem_default() -> Self {
        Self {
            stem_count: 5,
            mute_mask: 0,
            solo_mask: 0,
            stem_gain_bps: [8_500, 8_200, 7_600, 8_000, 7_800, 0, 0, 0],
        }
    }

    pub fn toggle_solo(&mut self, stem_idx: u32) {
        self.solo_mask = heart_toggle_stem_solo(self.solo_mask, stem_idx);
    }

    pub fn toggle_mute(&mut self, stem_idx: u32) {
        self.mute_mask = heart_toggle_stem_solo(self.mute_mask, stem_idx);
    }

    pub fn set_stem_gain_bps(&mut self, stem_idx: u32, gain_bps: u32) -> Result<(), &'static str> {
        if !admit_heart_stem_mix(stem_idx, 0, 1, gain_bps) || stem_idx >= self.stem_count {
            return Err("stem gain or index refused by Lean 4 ear-safety kernel (<= 0 dBFS)");
        }
        self.stem_gain_bps[stem_idx as usize] = gain_bps;
        Ok(())
    }

    pub fn active_mask(&self) -> u32 {
        heart_active_stem_mask(self.mute_mask, self.solo_mask, self.stem_count)
    }
}

/// Single deterministic symbolic musical note event at `PPQN = 960`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeatEvent {
    pub tick: u64,
    pub duration_ticks: u64,
    pub stem: u32,
    pub channel: u8,
    pub midi_note: u8,
    pub velocity: u8,
    pub gain_bps: u32,
}

impl BeatEvent {
    pub fn to_json_value(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert(String::from("tick"), JsonValue::Int(self.tick as i64));
        m.insert(
            String::from("durationTicks"),
            JsonValue::Int(self.duration_ticks as i64),
        );
        m.insert(String::from("stem"), JsonValue::Int(i64::from(self.stem)));
        m.insert(
            String::from("channel"),
            JsonValue::Int(i64::from(self.channel)),
        );
        m.insert(
            String::from("midiNote"),
            JsonValue::Int(i64::from(self.midi_note)),
        );
        m.insert(
            String::from("velocity"),
            JsonValue::Int(i64::from(self.velocity)),
        );
        m.insert(
            String::from("gainBps"),
            JsonValue::Int(i64::from(self.gain_bps)),
        );
        JsonValue::Object(m)
    }
}

/// Deterministic, BLAKE3-sealed symbolic musical score (`heart-score/v1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartBeatScore {
    pub title: String,
    pub bpm: u32,
    pub numerator: u32,
    pub denominator: u32,
    pub ppqn: u64,
    pub scale: ScaleKind,
    pub root_midi: u8,
    pub events: Vec<BeatEvent>,
    pub score_digest: String,
}

impl HeartBeatScore {
    pub fn seal_digest(&mut self) {
        let mut buf = format!(
            "{HEART_SCORE_SCHEMA}|{}|{}|{}/{}|{}|{}|{}",
            self.title,
            self.bpm,
            self.numerator,
            self.denominator,
            self.ppqn,
            self.scale.slug(),
            self.root_midi
        );
        for ev in &self.events {
            buf.push_str(&format!(
                "|{}:{}:{}:{}:{}:{}:{}",
                ev.tick, ev.duration_ticks, ev.stem, ev.channel, ev.midi_note, ev.velocity, ev.gain_bps
            ));
        }
        self.score_digest = format!("blake3:{}", hex_encode(&blake3(buf.as_bytes())));
    }

    pub fn to_json_value(&self) -> JsonValue {
        let mut m = BTreeMap::new();
        m.insert(String::from("schema"), JsonValue::Str(String::from(HEART_SCORE_SCHEMA)));
        m.insert(String::from("title"), JsonValue::Str(self.title.clone()));
        m.insert(String::from("bpm"), JsonValue::Int(i64::from(self.bpm)));
        m.insert(
            String::from("timeSignature"),
            JsonValue::Str(format!("{}/{}", self.numerator, self.denominator)),
        );
        m.insert(String::from("ppqn"), JsonValue::Int(self.ppqn as i64));
        m.insert(
            String::from("scale"),
            JsonValue::Str(String::from(self.scale.slug())),
        );
        m.insert(
            String::from("rootMidi"),
            JsonValue::Int(i64::from(self.root_midi)),
        );
        m.insert(
            String::from("eventCount"),
            JsonValue::Int(self.events.len() as i64),
        );
        m.insert(
            String::from("scoreDigest"),
            JsonValue::Str(self.score_digest.clone()),
        );
        m.insert(
            String::from("earSafeGainCeilingBps"),
            JsonValue::Int(i64::from(HEART_MAX_GAIN_BPS)),
        );
        m.insert(
            String::from("events"),
            JsonValue::Array(self.events.iter().map(BeatEvent::to_json_value).collect()),
        );
        JsonValue::Object(m)
    }
}

/// Generate a multi-stem deterministic Euclidean heartbeat score validated by Lean 4.35.0 kernels.
#[allow(clippy::too_many_arguments)]
pub fn generate_euclidean_heartbeat_score(
    title: &str,
    bpm: u32,
    root_midi: u8,
    scale: ScaleKind,
    pulses: usize,
    steps: usize,
    bars: u32,
) -> Result<HeartBeatScore, &'static str> {
    if !admit_heart_bpm(bpm) {
        return Err("BPM must be within Lean 4 heartbeat range 20..=300");
    }
    if !admit_heart_time_signature(4, 4) {
        return Err("invalid time signature");
    }
    if steps == 0 || steps > 32 || bars == 0 || bars > 64 {
        return Err("steps must be 1..=32 and bars must be 1..=64");
    }
    if !admit_heart_midi_event(root_midi, 96, 0) {
        return Err("root MIDI note must be 0..=127");
    }

    let pattern = euclidean_pattern(pulses, steps);
    let bar_ticks = HEART_PPQN * 4;
    let step_ticks = (bar_ticks / (steps as u64)).max(1);
    let mut events = Vec::new();

    for bar in 0..u64::from(bars) {
        let bar_start = bar * bar_ticks;
        // Stem 0 (Drums): subtle heartbeat lub-dub pulse on beats 1 and 3
        for &(beat_off, note, vel) in &[(0u64, 36u8, 102u8), (HEART_PPQN / 2, 36u8, 76u8), (HEART_PPQN * 2, 38u8, 88u8)] {
            if admit_heart_tick_advance(bar_start, beat_off, HEART_PPQN)
                && admit_heart_midi_event(note, vel, 9)
                && admit_heart_stem_mix(0, 0, 1, 8_500)
            {
                events.push(BeatEvent {
                    tick: bar_start + beat_off,
                    duration_ticks: HEART_PPQN / 4,
                    stem: 0,
                    channel: 9,
                    midi_note: note,
                    velocity: vel,
                    gain_bps: 8_500,
                });
            }
        }
        // Stem 1 (Bass): warm root-fifth anchor
        let bass_deg = if bar % 2 == 0 { 0u8 } else { 4u8 };
        let bass_root = root_midi.saturating_sub(12).max(24);
        if let Some(bn) = quantize_degree(bass_root, scale, bass_deg) {
            if admit_heart_stem_mix(1, 0, 2, 8_200) {
                events.push(BeatEvent {
                    tick: bar_start,
                    duration_ticks: HEART_PPQN * 2,
                    stem: 1,
                    channel: 1,
                    midi_note: bn,
                    velocity: 92,
                    gain_bps: 8_200,
                });
            }
        }
        // Stem 3 (Melodic Heartbeat / Piano-Wood): Euclidean pulse locked to scale
        for (idx, &hit) in pattern.iter().enumerate() {
            if !hit {
                continue;
            }
            let off = (idx as u64) * step_ticks;
            let deg = ((idx as u64 + bar * 2) % 7) as u8;
            if let Some(mn) = quantize_degree(root_midi, scale, deg) {
                let vel = if idx == 0 { 104u8 } else { 82u8 };
                if admit_heart_tick_advance(bar_start, off, HEART_PPQN)
                    && admit_heart_midi_event(mn, vel, 0)
                    && admit_heart_stem_mix(3, 0, 3, 8_000)
                {
                    events.push(BeatEvent {
                        tick: bar_start + off,
                        duration_ticks: step_ticks,
                        stem: 3,
                        channel: 0,
                        midi_note: mn,
                        velocity: vel,
                        gain_bps: 8_000,
                    });
                }
            }
        }
    }

    events.sort_by(|a, b| a.tick.cmp(&b.tick).then_with(|| a.stem.cmp(&b.stem)));
    let mut score = HeartBeatScore {
        title: title.to_string(),
        bpm,
        numerator: 4,
        denominator: 4,
        ppqn: HEART_PPQN,
        scale,
        root_midi,
        events,
        score_digest: String::new(),
    };
    score.seal_digest();
    Ok(score)
}
