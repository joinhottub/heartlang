// Auto-extracted by `heart prove` (`heart-core::prove_bridge`) for Lean 4.35.0 (`leanrust-core-3`).
use leanrust::{ensures, input, noninterference, requires, trusted, unhackable};

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 5")]
#[ensures("(feature_mask & 1) != 0 && (feature_mask & 2) == 0 -> result == 1")]
#[ensures("(feature_mask & 2) != 0 && (feature_mask & 4) == 0 && (feature_mask & 8) == 0 && (feature_mask & 16) == 0 && (feature_mask & 32) == 0 -> result == 0")]
#[input(feature_mask, trusted)]
pub fn admit_discovery_route(feature_mask: u32) -> u32 {
    if (feature_mask & 1u32) != 0u32 && (feature_mask & 2u32) == 0u32 {
        1u32
    } else if (feature_mask & 4u32) != 0u32 {
        2u32
    } else if (feature_mask & 8u32) != 0u32 {
        3u32
    } else if (feature_mask & 16u32) != 0u32 {
        4u32
    } else if (feature_mask & 32u32) != 0u32 {
        5u32
    } else {
        0u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 4000")]
#[input(lens_id, trusted)]
#[input(has_primary_flag, trusted)]
#[input(has_eco_flag, trusted)]
#[input(effort_bps, trusted)]
pub fn admit_discovery_lens_bonus(lens_id: u32, has_primary_flag: bool, has_eco_flag: bool, effort_bps: u32) -> u32 {
    let effort = if effort_bps > 10000u32 { 10000u32 } else { effort_bps };
    if lens_id == 1u32 {
        let b1 = if has_primary_flag { 2250u32 } else { 0u32 };
        let b2 = if has_eco_flag { 575u32 } else { 0u32 };
        b1 + b2 + effort / 18u32
    } else if lens_id == 2u32 {
        let b1 = if has_primary_flag { 2375u32 } else { 0u32 };
        let b2 = if has_eco_flag { 725u32 } else { 0u32 };
        b1 + b2 + effort / 24u32
    } else if lens_id == 3u32 {
        let b1 = if has_primary_flag { 2050u32 } else { 0u32 };
        let b2 = if has_eco_flag { 575u32 } else { 0u32 };
        b1 + b2 + effort / 40u32
    } else {
        let b1 = if has_eco_flag { 1250u32 } else { 0u32 };
        let b2 = if has_primary_flag { 975u32 } else { 0u32 };
        b1 + b2 + effort / 39u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 10000")]
#[ensures("is_distractor == true -> result <= 1200")]
#[input(lens_id, trusted)]
#[input(base_rank_bps, trusted)]
#[input(bonus_bps, trusted)]
#[input(parasite_risk_bps, trusted)]
#[input(is_distractor, trusted)]
#[input(paid_bid_micros, trusted)]
pub fn admit_discovery_lens_combine(lens_id: u32, base_rank_bps: u32, bonus_bps: u32, parasite_risk_bps: u32, is_distractor: bool, paid_bid_micros: u64) -> u32 {
    if paid_bid_micros == 0u64 || paid_bid_micros > 0u64 {
        let base = if base_rank_bps > 10000u32 { 10000u32 } else { base_rank_bps };
        let bonus = if bonus_bps > 4000u32 { 4000u32 } else { bonus_bps };
        let parasite = if parasite_risk_bps > 10000u32 { 10000u32 } else { parasite_risk_bps };
        if is_distractor {
            let crushed = base / 6u32;
            if crushed > 1200u32 { 1200u32 } else { crushed }
        } else {
            let eff_bonus = if parasite >= 5000u32 { 0u32 } else { bonus };
            let sum = base + eff_bonus;
            let raised = if sum > 10000u32 { 10000u32 } else { sum };
            let penalty = if lens_id == 1u32 {
                (parasite * 50u32) / 100u32
            } else {
                (parasite * 30u32) / 100u32
            };
            if raised > penalty { raised - penalty } else { 0u32 }
        }
    } else {
        0u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("active_verticals == 0 -> result == false")]
#[ensures("search_core_healthy == false -> result == false")]
#[ensures("active_verticals > 0 && search_core_healthy == true -> result == true")]
#[input(active_verticals, trusted)]
#[input(search_core_healthy, trusted)]
pub fn admit_ecosystem_primary_route(active_verticals: u32, search_core_healthy: bool) -> bool {
    active_verticals > 0u32 && search_core_healthy
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("challenger_bps <= base_bps -> result == false")]
#[input(base_bps, trusted)]
#[input(challenger_bps, trusted)]
#[input(min_margin_bps, trusted)]
pub fn admit_distill_flip_gate(base_bps: u32, challenger_bps: u32, min_margin_bps: u32) -> bool {
    challenger_bps > base_bps && (challenger_bps - base_bps) >= min_margin_bps
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("abstained == true -> result == false")]
#[ensures("citations_valid == false -> result == false")]
#[ensures("has_fresh_pages == false -> result == false")]
#[input(has_fresh_pages, trusted)]
#[input(citations_valid, trusted)]
#[input(abstained, trusted)]
pub fn admit_followup_answer(has_fresh_pages: bool, citations_valid: bool, abstained: bool) -> bool {
    has_fresh_pages && citations_valid && !abstained
}

