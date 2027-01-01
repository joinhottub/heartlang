// Auto-extracted by `heart prove` (`heart-core::prove_bridge`) for Lean 4.35.0 (`leanrust-core-3`).
use leanrust::{ensures, input, noninterference, requires, trusted, unhackable};

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("route_id == 0 || route_id > 15 -> result == false")]
#[ensures("is_get_or_head == false -> result == false")]
#[ensures("route_id >= 1 && route_id <= 15 && is_get_or_head == true -> result == true")]
#[input(route_id, trusted)]
#[input(is_get_or_head, trusted)]
pub fn admit_tech_route_method(route_id: u8, is_get_or_head: bool) -> bool {
    if route_id == 0u8 || route_id > 15u8 {
        false
    } else {
        is_get_or_head
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("scope_code > 8 -> result == false")]
#[ensures("scope_code <= 8 -> result == true")]
#[input(scope_code, trusted)]
pub fn admit_tech_scope_code(scope_code: u8) -> bool {
    scope_code <= 8u8
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("safe_code > 2 -> result == false")]
#[ensures("safe_code <= 2 -> result == true")]
#[input(safe_code, trusted)]
pub fn admit_tech_safe_level(safe_code: u8) -> bool {
    safe_code <= 2u8
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("searches > 1000000000 -> result == false")]
#[ensures("searches <= 1000000000 -> result == true")]
#[input(searches, trusted)]
pub fn admit_tech_search_count(searches: u64) -> bool {
    searches <= 1000000000u64
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("searches <= 2500 -> result == 0")]
#[ensures("searches > 1000000000 -> result == 0")]
#[ensures("result <= 35074875")]
#[input(searches, trusted)]
pub fn compute_tech_pricing_total_cents(searches: u64) -> u64 {
    if searches <= 2500u64 || searches > 1000000000u64 {
        0u64
    } else if searches <= 5000000u64 {
        ((searches - 2500u64) * 50u64 + 500u64) / 1000u64
    } else {
        (249875000u64 + (searches - 5000000u64) * 35u64 + 500u64) / 1000u64
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("result <= 10000")]
#[ensures("organic_score_bps <= 10000 -> result == organic_score_bps")]
#[ensures("organic_score_bps > 10000 -> result == 10000")]
#[input(organic_score_bps, trusted)]
#[input(paid_bid_micros, trusted)]
pub fn admit_tech_organic_isolation(organic_score_bps: u32, paid_bid_micros: u64) -> u32 {
    if paid_bid_micros == 0u64 || paid_bid_micros > 0u64 {
        if organic_score_bps > 10000u32 {
            10000u32
        } else {
            organic_score_bps
        }
    } else {
        0u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("scheme_code == 0 || scheme_code > 4 -> result == false")]
#[ensures("scheme_code >= 1 && scheme_code <= 4 -> result == true")]
#[input(scheme_code, trusted)]
pub fn admit_tech_url_scheme_code(scheme_code: u8) -> bool {
    scheme_code >= 1u8 && scheme_code <= 4u8
}

