// SPDX-License-Identifier: Apache-2.0 OR MIT
// Copyright 2026 Hottub, Inc.

//! Deterministic musical sonification of Heart build, test, and Lean 4 proof
//! outcomes into `heart-score/v1` symbolic event scores (zero ambient audio I/O).

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use heart_verified::{admit_heart_midi_event, admit_heart_stem_mix, HEART_PPQN};

use crate::music::{build_chord_notes, BeatEvent, ChordQuality, HeartBeatScore, ScaleKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildOutcome {
    /// Lean 4 kernel proof certified (`0 sorry`, standard axioms only).
    Certified,
    /// Heart offline VM or native test suite passed cleanly.
    TestsPassed,
    /// Compilation succeeded with advisory warnings.
    Warning,
    /// Trust Envelope or Lean 4 gate refused the artifact.
    Refused,
}

impl BuildOutcome {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "certified" | "proved" | "lean4" => Some(Self::Certified),
            "passed" | "ok" | "tests" => Some(Self::TestsPassed),
            "warning" | "warn" => Some(Self::Warning),
            "refused" | "failed" | "fail" | "error" => Some(Self::Refused),
            _ => None,
        }
    }
}

/// Map a compiler/test/proof outcome to a deterministic, ear-safe `heart-score/v1` chime.
pub fn sonify_build_outcome(outcome: BuildOutcome) -> HeartBeatScore {
    let (title, bpm, scale, root, quality, vel, step_ticks) = match outcome {
        BuildOutcome::Certified => (
            "Heart Lean 4 Certified Chime",
            96u32,
            ScaleKind::Lydian,
            60u8,
            ChordQuality::Maj9,
            90u8,
            HEART_PPQN / 4,
        ),
        BuildOutcome::TestsPassed => (
            "Heart Tests Passed Cue",
            108u32,
            ScaleKind::Dorian,
            62u8,
            ChordQuality::Maj7,
            84u8,
            HEART_PPQN / 4,
        ),
        BuildOutcome::Warning => (
            "Heart Advisory Warning Cue",
            88u32,
            ScaleKind::Mixolydian,
            60u8,
            ChordQuality::Sus4,
            72u8,
            HEART_PPQN / 3,
        ),
        BuildOutcome::Refused => (
            "Heart Gate Refused Pulse",
            72u32,
            ScaleKind::Phrygian,
            52u8,
            ChordQuality::Minor,
            64u8,
            HEART_PPQN / 2,
        ),
    };

    let notes = build_chord_notes(root, quality);
    let mut events = Vec::new();
    for (idx, &note) in notes.iter().enumerate() {
        if admit_heart_midi_event(note, vel, 0) && admit_heart_stem_mix(3, 0, (idx + 1) as u32, 7_500)
        {
            events.push(BeatEvent {
                tick: (idx as u64) * step_ticks,
                duration_ticks: step_ticks * 2,
                stem: 3,
                channel: 0,
                midi_note: note,
                velocity: vel,
                gain_bps: 7_500,
            });
        }
    }

    let mut score = HeartBeatScore {
        title: String::from(title),
        bpm,
        numerator: 4,
        denominator: 4,
        ppqn: HEART_PPQN,
        scale,
        root_midi: root,
        events,
        score_digest: String::new(),
    };
    score.seal_digest();
    score
}
