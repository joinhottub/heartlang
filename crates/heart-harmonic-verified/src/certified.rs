// Auto-extracted by `heart prove` (`heart-core::prove_bridge`) for Lean 4.35.0 (`leanrust-core-3`).
use leanrust::{ensures, input, noninterference, requires, trusted, unhackable};

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("is_chrome_private == true -> result == false")]
#[ensures("is_dangerous_scheme == true -> result == false")]
#[ensures("scheme_code == 0 || scheme_code > 5 -> result == false")]
#[ensures("result == true -> is_chrome_private == false && is_dangerous_scheme == false && scheme_code >= 1 && scheme_code <= 5")]
#[input(scheme_code, trusted)]
#[input(is_chrome_private, trusted)]
#[input(is_dangerous_scheme, trusted)]
pub fn admit_harmonic_public_url_scheme(scheme_code: u32, is_chrome_private: bool, is_dangerous_scheme: bool) -> bool {
    if is_chrome_private || is_dangerous_scheme {
        false
    } else {
        scheme_code >= 1u32 && scheme_code <= 5u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("capacity == 0 || capacity > 4194304 -> result == false")]
#[ensures("input_len == 0 || input_len > capacity -> result == false")]
#[ensures("result == true -> input_len >= 1 && input_len <= capacity && capacity <= 4194304")]
#[input(input_len, trusted)]
#[input(capacity, trusted)]
pub fn admit_harmonic_webui_frame(input_len: u64, capacity: u64) -> bool {
    if capacity == 0u64 || capacity > 4194304u64 {
        false
    } else {
        input_len > 0u64 && input_len <= capacity
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("import_count != 0 -> result == false")]
#[ensures("has_memory == false || has_reserve == false || has_seam_export == false -> result == false")]
#[ensures("uses_simd128 == true -> result == false")]
#[ensures("max_pages == 0 || max_pages > 64 -> result == false")]
#[ensures("artifact_bytes < 8 || artifact_bytes > 2097152 -> result == false")]
#[ensures("result == true -> import_count == 0 && has_memory == true && has_reserve == true && has_seam_export == true && uses_simd128 == false && max_pages >= 1 && max_pages <= 64 && artifact_bytes >= 8 && artifact_bytes <= 2097152")]
#[input(import_count, trusted)]
#[input(has_memory, trusted)]
#[input(has_reserve, trusted)]
#[input(has_seam_export, trusted)]
#[input(uses_simd128, trusted)]
#[input(max_pages, trusted)]
#[input(artifact_bytes, trusted)]
pub fn admit_harmonic_pod_sandbox(import_count: u32, has_memory: bool, has_reserve: bool, has_seam_export: bool, uses_simd128: bool, max_pages: u32, artifact_bytes: u32) -> bool {
    if import_count != 0u32 || uses_simd128 {
        false
    } else if !has_memory || !has_reserve || !has_seam_export {
        false
    } else if max_pages == 0u32 || max_pages > 64u32 {
        false
    } else {
        artifact_bytes >= 8u32 && artifact_bytes <= 2097152u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("is_private == true -> result == false")]
#[ensures("is_surf_query == true || is_direct_address == true -> result == false")]
#[ensures("prefix_len < 2 -> result == false")]
#[ensures("disclosure_visible == false || sponsor_named == false || trusted_click_https == false -> result == false")]
#[ensures("sponsored_count >= 1 -> result == false")]
#[ensures("result == true -> is_private == false && is_surf_query == false && is_direct_address == false && prefix_len >= 2 && disclosure_visible == true && sponsor_named == true && trusted_click_https == true && sponsored_count == 0")]
#[input(is_private, trusted)]
#[input(is_surf_query, trusted)]
#[input(is_direct_address, trusted)]
#[input(prefix_len, trusted)]
#[input(disclosure_visible, trusted)]
#[input(sponsor_named, trusted)]
#[input(trusted_click_https, trusted)]
#[input(sponsored_count, trusted)]
pub fn admit_harmonic_sponsored_row(is_private: bool, is_surf_query: bool, is_direct_address: bool, prefix_len: u32, disclosure_visible: bool, sponsor_named: bool, trusted_click_https: bool, sponsored_count: u8) -> bool {
    if is_private || is_surf_query || is_direct_address {
        false
    } else if prefix_len < 2u32 || sponsored_count >= 1u8 {
        false
    } else {
        disclosure_visible && sponsor_named && trusted_click_https
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("mode_code > 4 -> result == false")]
#[ensures("tab_count == 0 || tab_count > 512 -> result == false")]
#[ensures("preserves_active_tab == false -> result == false")]
#[ensures("preserves_pinned_tabs == false -> result == false")]
#[ensures("mode_code == 4 && (target_count == 0 || target_count >= tab_count) -> result == false")]
#[ensures("(mode_code == 1 || mode_code == 2) && (target_count < 2 || target_count > tab_count) -> result == false")]
#[ensures("mode_code == 3 && (target_count == 0 || target_count > tab_count) -> result == false")]
#[ensures("result == true -> mode_code <= 4 && tab_count >= 1 && tab_count <= 512 && preserves_active_tab == true && preserves_pinned_tabs == true")]
#[input(mode_code, trusted)]
#[input(tab_count, trusted)]
#[input(target_count, trusted)]
#[input(preserves_active_tab, trusted)]
#[input(preserves_pinned_tabs, trusted)]
pub fn admit_harmonic_tab_compress(mode_code: u32, tab_count: u32, target_count: u32, preserves_active_tab: bool, preserves_pinned_tabs: bool) -> bool {
    if mode_code > 4u32 || tab_count == 0u32 || tab_count > 512u32 {
        false
    } else if !preserves_active_tab || !preserves_pinned_tabs {
        false
    } else if mode_code == 0u32 {
        target_count <= tab_count
    } else if mode_code == 1u32 || mode_code == 2u32 {
        target_count >= 2u32 && target_count <= tab_count
    } else if mode_code == 3u32 {
        target_count >= 1u32 && target_count <= tab_count
    } else {
        target_count >= 1u32 && target_count < tab_count
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("state_code > 4 || action_code > 5 -> result == false")]
#[ensures("action_code == 0 && (state_code != 2 || file_exists == false || can_open == false || is_dangerous == true || reveal_only == true) -> result == false")]
#[ensures("action_code == 1 && (state_code != 2 || file_exists == false) -> result == false")]
#[ensures("action_code == 2 && state_code != 0 -> result == false")]
#[ensures("action_code == 3 && (can_resume == false || state_code == 0 || state_code == 2) -> result == false")]
#[ensures("action_code == 4 && state_code != 0 && state_code != 1 -> result == false")]
#[ensures("action_code == 5 && (state_code == 0 || state_code == 1) -> result == false")]
#[input(state_code, trusted)]
#[input(action_code, trusted)]
#[input(can_open, trusted)]
#[input(can_resume, trusted)]
#[input(file_exists, trusted)]
#[input(is_dangerous, trusted)]
#[input(reveal_only, trusted)]
pub fn admit_harmonic_download_action(state_code: u32, action_code: u32, can_open: bool, can_resume: bool, file_exists: bool, is_dangerous: bool, reveal_only: bool) -> bool {
    if state_code > 4u32 || action_code > 5u32 {
        false
    } else if action_code == 0u32 {
        state_code == 2u32 && file_exists && can_open && !is_dangerous && !reveal_only
    } else if action_code == 1u32 {
        state_code == 2u32 && file_exists
    } else if action_code == 2u32 {
        state_code == 0u32
    } else if action_code == 3u32 {
        can_resume && (state_code == 1u32 || state_code == 3u32 || state_code == 4u32)
    } else if action_code == 4u32 {
        state_code == 0u32 || state_code == 1u32
    } else {
        state_code >= 2u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("is_private == true && allow_disk_write == true -> result == false")]
#[ensures("is_private == true && allow_sponsor_ads == true -> result == false")]
#[ensures("is_private == true && allow_preview_capture == true -> result == false")]
#[ensures("is_private == true && allow_lna == true -> result == false")]
#[ensures("is_private == false -> result == true")]
#[ensures("is_private == true && allow_disk_write == false && allow_sponsor_ads == false && allow_preview_capture == false && allow_lna == false -> result == true")]
#[input(is_private, trusted)]
#[input(allow_disk_write, trusted)]
#[input(allow_sponsor_ads, trusted)]
#[input(allow_preview_capture, trusted)]
#[input(allow_lna, trusted)]
pub fn admit_harmonic_private_mode(is_private: bool, allow_disk_write: bool, allow_sponsor_ads: bool, allow_preview_capture: bool, allow_lna: bool) -> bool {
    if is_private {
        !allow_disk_write && !allow_sponsor_ads && !allow_preview_capture && !allow_lna
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("is_foreground_request == false -> result == false")]
#[ensures("is_external_protocol == true -> result == false")]
#[ensures("active_tab_count == 0 || active_tab_count > 512 -> result == false")]
#[ensures("hold_ms == 0 || hold_ms > 350 -> result == false")]
#[ensures("is_local_surf_page == true && hold_ms > 220 -> result == false")]
#[ensures("result == true -> is_foreground_request == true && is_external_protocol == false && active_tab_count >= 1 && active_tab_count <= 512 && hold_ms >= 1 && hold_ms <= 350")]
#[input(is_foreground_request, trusted)]
#[input(is_external_protocol, trusted)]
#[input(is_local_surf_page, trusted)]
#[input(hold_ms, trusted)]
#[input(active_tab_count, trusted)]
pub fn admit_harmonic_smooth_reveal(is_foreground_request: bool, is_external_protocol: bool, is_local_surf_page: bool, hold_ms: u32, active_tab_count: u32) -> bool {
    if !is_foreground_request || is_external_protocol {
        false
    } else if active_tab_count == 0u32 || active_tab_count > 512u32 {
        false
    } else if hold_ms == 0u32 || hold_ms > 350u32 {
        false
    } else if is_local_surf_page && hold_ms > 220u32 {
        false
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("wpm < 100 || wpm > 600 -> result == false")]
#[ensures("word_count > 200000 -> result == false")]
#[ensures("word_count == 0 && reported_minutes != 0 -> result == false")]
#[ensures("word_count > 0 && (reported_minutes == 0 || reported_minutes > 1440) -> result == false")]
#[ensures("result == true -> wpm >= 100 && wpm <= 600 && word_count <= 200000 && reported_minutes <= 1440")]
#[input(word_count, trusted)]
#[input(wpm, trusted)]
#[input(reported_minutes, trusted)]
pub fn admit_harmonic_reading_budget(word_count: u32, wpm: u32, reported_minutes: u32) -> bool {
    if wpm < 100u32 || wpm > 600u32 || word_count > 200_000u32 {
        false
    } else if word_count == 0u32 {
        reported_minutes == 0u32
    } else {
        reported_minutes >= 1u32 && reported_minutes <= 1440u32
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("input_len > 65536 || total_params > 256 -> result == false")]
#[ensures("stripped_params > total_params -> result == false")]
#[ensures("output_len > input_len -> result == false")]
#[ensures("result == true -> input_len <= 65536 && total_params <= 256 && stripped_params <= total_params && output_len <= input_len")]
#[input(total_params, trusted)]
#[input(stripped_params, trusted)]
#[input(output_len, trusted)]
#[input(input_len, trusted)]
pub fn admit_harmonic_tracker_strip_budget(total_params: u32, stripped_params: u32, output_len: u32, input_len: u32) -> bool {
    if input_len > 65_536u32 || total_params > 256u32 {
        false
    } else if stripped_params > total_params || output_len > input_len {
        false
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("max_slug_len == 0 || max_slug_len > 128 -> result == false")]
#[ensures("output_len > max_slug_len || output_len > input_len -> result == false")]
#[ensures("has_edge_dash == true -> result == false")]
#[ensures("input_len == 0 && output_len != 0 -> result == false")]
#[ensures("result == true -> max_slug_len >= 1 && max_slug_len <= 128 && output_len <= max_slug_len && output_len <= input_len && has_edge_dash == false")]
#[input(input_len, trusted)]
#[input(output_len, trusted)]
#[input(max_slug_len, trusted)]
#[input(has_edge_dash, trusted)]
pub fn admit_harmonic_slug_bounds(input_len: u32, output_len: u32, max_slug_len: u32, has_edge_dash: bool) -> bool {
    if max_slug_len == 0u32 || max_slug_len > 128u32 {
        false
    } else if has_edge_dash || output_len > max_slug_len || output_len > input_len {
        false
    } else if input_len == 0u32 {
        output_len == 0u32
    } else {
        true
    }
}

#[unhackable]
#[noninterference]
#[trusted]
#[ensures("import_count != 0 || uses_simd128 == true || has_pod_manifest == false -> result == false")]
#[ensures("wasm_bytes < 8 || wasm_bytes > 65536 -> result == false")]
#[ensures("slab_bytes < 4096 || slab_bytes > 65536 -> result == false")]
#[ensures("initial_pages == 0 || initial_pages > max_pages || max_pages > 16 -> result == false")]
#[ensures("result == true -> import_count == 0 && uses_simd128 == false && has_pod_manifest == true && wasm_bytes >= 8 && wasm_bytes <= 65536 && slab_bytes >= 4096 && slab_bytes <= 65536 && initial_pages >= 1 && initial_pages <= max_pages && max_pages <= 16")]
#[input(wasm_bytes, trusted)]
#[input(slab_bytes, trusted)]
#[input(initial_pages, trusted)]
#[input(max_pages, trusted)]
#[input(import_count, trusted)]
#[input(uses_simd128, trusted)]
#[input(has_pod_manifest, trusted)]
pub fn admit_harmonic_heart_pod_seal(wasm_bytes: u32, slab_bytes: u32, initial_pages: u32, max_pages: u32, import_count: u32, uses_simd128: bool, has_pod_manifest: bool) -> bool {
    if import_count != 0u32 || uses_simd128 || !has_pod_manifest {
        false
    } else if wasm_bytes < 8u32 || wasm_bytes > 65_536u32 {
        false
    } else if slab_bytes < 4096u32 || slab_bytes > 65_536u32 {
        false
    } else {
        initial_pages >= 1u32 && initial_pages <= max_pages && max_pages <= 16u32
    }
}

