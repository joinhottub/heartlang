// Auto-extracted by `heart prove` (`heart-core::prove_bridge`) for Lean 4.35.0 (`leanrust-core-3`).
use leanrust::{ensures, input, noninterference, requires, trusted, unhackable};

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("min_frames == 0 || max_frames == 0 || min_frames > max_frames || max_frames > 32768 -> result == false")]
#[ensures("chosen_frames < min_frames || chosen_frames > max_frames -> result == false")]
#[ensures("is_realtime == true && chosen_frames != auto_frames -> result == false")]
#[ensures("result == true -> min_frames >= 1 && max_frames <= 32768 && chosen_frames >= min_frames && chosen_frames <= max_frames")]
#[input(is_realtime, trusted)]
#[input(auto_frames, trusted)]
#[input(chosen_frames, trusted)]
#[input(min_frames, trusted)]
#[input(max_frames, trusted)]
pub fn admit_audio_realtime_buffer_protection(is_realtime: bool, auto_frames: u32, chosen_frames: u32, min_frames: u32, max_frames: u32) -> bool {
    if min_frames == 0u32 || max_frames == 0u32 || min_frames > max_frames || max_frames > 32_768u32 {
        false
    } else if chosen_frames < min_frames || chosen_frames > max_frames {
        false
    } else if is_realtime {
        chosen_frames == auto_frames
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("sample_rate_hz < 8000 || sample_rate_hz > 384000 -> result == false")]
#[ensures("declick_frames < 48 || declick_frames > 2304 -> result == false")]
#[ensures("drain_timeout_ms < 20 || drain_timeout_ms > 75 -> result == false")]
#[ensures("result == true -> sample_rate_hz >= 8000 && sample_rate_hz <= 384000 && declick_frames >= 48 && declick_frames <= 2304 && drain_timeout_ms >= 20 && drain_timeout_ms <= 75")]
#[input(sample_rate_hz, trusted)]
#[input(declick_frames, trusted)]
#[input(drain_timeout_ms, trusted)]
pub fn admit_audio_declick_ramp_bounds(sample_rate_hz: u32, declick_frames: u32, drain_timeout_ms: u32) -> bool {
    sample_rate_hz >= 8_000u32
        && sample_rate_hz <= 384_000u32
        && declick_frames >= 48u32
        && declick_frames <= 2_304u32
        && drain_timeout_ms >= 20u32
        && drain_timeout_ms <= 75u32
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("pref_code > 2 -> result == false")]
#[ensures("pref_code == 1 && preserve_master == true -> result == false")]
#[ensures("pref_code == 2 && preserve_master == false -> result == false")]
#[ensures("pref_code == 0 && is_jam == true && preserve_master == false -> result == false")]
#[ensures("pref_code == 0 && is_jam == false && is_declared_music == true && preserve_master == false -> result == false")]
#[ensures("pref_code == 0 && is_jam == false && is_declared_music == false && is_podcast == true && preserve_master == true -> result == false")]
#[input(pref_code, trusted)]
#[input(is_jam, trusted)]
#[input(is_declared_music, trusted)]
#[input(is_podcast, trusted)]
#[input(preserve_master, trusted)]
pub fn admit_audio_program_treatment(pref_code: u32, is_jam: bool, is_declared_music: bool, is_podcast: bool, preserve_master: bool) -> bool {
    if pref_code > 2u32 {
        false
    } else if pref_code == 1u32 {
        !preserve_master
    } else if pref_code == 2u32 {
        preserve_master
    } else if is_jam || is_declared_music {
        preserve_master
    } else if is_podcast {
        !preserve_master
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("half_bpm < 80 || half_bpm > 600 -> result == false")]
#[ensures("ppqn != 960 || ticks_per_midi_pulse != 40 -> result == false")]
#[ensures("lookahead_ms < 10 || lookahead_ms > 2000 -> result == false")]
#[ensures("result == true -> half_bpm >= 80 && half_bpm <= 600 && ppqn == 960 && ticks_per_midi_pulse == 40 && lookahead_ms >= 10 && lookahead_ms <= 2000")]
#[input(half_bpm, trusted)]
#[input(ppqn, trusted)]
#[input(ticks_per_midi_pulse, trusted)]
#[input(lookahead_ms, trusted)]
pub fn admit_audio_midi_clock_tempo(half_bpm: u32, ppqn: u32, ticks_per_midi_pulse: u32, lookahead_ms: u32) -> bool {
    half_bpm >= 80u32
        && half_bpm <= 600u32
        && ppqn == 960u32
        && ticks_per_midi_pulse == 40u32
        && lookahead_ms >= 10u32
        && lookahead_ms <= 2_000u32
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("gain_bps > 10000 -> result == false")]
#[ensures("channel_audible == true && gain_bps == 0 -> result == false")]
#[ensures("any_solo_active == true && channel_is_solo == false && channel_audible == true -> result == false")]
#[ensures("any_solo_active == false && channel_is_muted == true && channel_audible == true -> result == false")]
#[ensures("result == true -> gain_bps <= 10000")]
#[input(gain_bps, trusted)]
#[input(channel_is_muted, trusted)]
#[input(any_solo_active, trusted)]
#[input(channel_is_solo, trusted)]
#[input(channel_audible, trusted)]
pub fn admit_audio_ear_safe_mixer_channel(gain_bps: u32, channel_is_muted: bool, any_solo_active: bool, channel_is_solo: bool, channel_audible: bool) -> bool {
    if gain_bps > 10_000u32 {
        false
    } else if !channel_audible {
        true
    } else if gain_bps == 0u32 {
        false
    } else if any_solo_active {
        channel_is_solo
    } else {
        !channel_is_muted
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("settle_ms < 50 || settle_ms > 2000 -> result == false")]
#[ensures("webrtc_recheck_ms < 250 || webrtc_recheck_ms > 5000 -> result == false")]
#[ensures("suppressed_edges > 1000000 -> result == false")]
#[ensures("result == true -> settle_ms >= 50 && settle_ms <= 2000 && webrtc_recheck_ms >= 250 && webrtc_recheck_ms <= 5000 && suppressed_edges <= 1000000")]
#[input(settle_ms, trusted)]
#[input(webrtc_recheck_ms, trusted)]
#[input(suppressed_edges, trusted)]
pub fn admit_audio_audit_coalesce_budget(settle_ms: u64, webrtc_recheck_ms: u64, suppressed_edges: u64) -> bool {
    settle_ms >= 50u64
        && settle_ms <= 2_000u64
        && webrtc_recheck_ms >= 250u64
        && webrtc_recheck_ms <= 5_000u64
        && suppressed_edges <= 1_000_000u64
}

