use crate::Metric;
use serde::{Deserialize, Serialize};

/// Raw Mach virtual memory page counters retrieved from `host_statistics64(HOST_VM_INFO64)`
/// (or verified `vm_stat` output) paired with physical RAM total and swap usage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawVmCounters {
    pub total_bytes: u64,
    pub page_size: u64,
    /// Anonymous pages (`vm_statistics64.internal_page_count`).
    pub internal_pages: u64,
    /// Purgeable pages (`vm_statistics64.purgeable_count`).
    pub purgeable_pages: u64,
    /// Wired kernel/GPU pages (`vm_statistics64.wire_count`).
    pub wired_pages: u64,
    /// Compressed memory pages (`vm_statistics64.compressor_page_count`).
    pub compressor_pages: u64,
    /// File-backed external cache pages (`vm_statistics64.external_page_count`).
    pub external_pages: u64,
    pub free_pages: u64,
    pub active_pages: u64,
    pub inactive_pages: u64,
    pub speculative_pages: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
}

/// Single-source-of-truth macOS memory breakdown matching Activity Monitor semantics:
///
/// - `app_memory_bytes = (internal_pages - purgeable_pages) * page_size`
/// - `wired_bytes      = wired_pages * page_size`
/// - `compressed_bytes = compressor_pages * page_size`
/// - `used_bytes       = app_memory_bytes + wired_bytes + compressed_bytes` (clamped to `total_bytes`)
/// - `available_bytes  = total_bytes - used_bytes`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemoryBreakdown {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub app_memory_bytes: u64,
    pub wired_bytes: u64,
    pub compressed_bytes: u64,
    pub cached_files_bytes: u64,
    pub used_pct: f64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
}

/// Single authoritative RAM calculation function shared by Menu Bar, Cockpit,
/// Clean Memory delta, Benchmark, and Debug views.
pub fn compute_memory(raw: &RawVmCounters) -> Metric<MemoryBreakdown> {
    if raw.total_bytes == 0 {
        return Metric::Unavailable("Physical memory total (hw.memsize) returned 0".into());
    }
    if raw.page_size == 0 || !raw.page_size.is_power_of_two() {
        return Metric::Unavailable(format!("Invalid VM page size: {}", raw.page_size));
    }

    let app_pages = raw.internal_pages.saturating_sub(raw.purgeable_pages);
    let app_memory_bytes = app_pages.saturating_mul(raw.page_size);
    let wired_bytes = raw.wired_pages.saturating_mul(raw.page_size);
    let compressed_bytes = raw.compressor_pages.saturating_mul(raw.page_size);
    let cached_files_bytes = raw
        .external_pages
        .saturating_add(raw.purgeable_pages)
        .saturating_mul(raw.page_size);

    let used_bytes = app_memory_bytes
        .saturating_add(wired_bytes)
        .saturating_add(compressed_bytes)
        .min(raw.total_bytes);
    let available_bytes = raw.total_bytes.saturating_sub(used_bytes);
    let used_pct = ((used_bytes as f64 / raw.total_bytes as f64) * 100.0).clamp(0.0, 100.0);

    Metric::Value(MemoryBreakdown {
        total_bytes: raw.total_bytes,
        used_bytes,
        available_bytes,
        app_memory_bytes,
        wired_bytes,
        compressed_bytes,
        cached_files_bytes,
        used_pct,
        swap_used_bytes: raw.swap_used_bytes,
        swap_total_bytes: raw.swap_total_bytes,
    })
}

/// Computes reclaimed memory bytes between two single-source `MemoryBreakdown` snapshots.
pub fn compute_reclaimed_bytes(before: &MemoryBreakdown, after: &MemoryBreakdown) -> u64 {
    after.available_bytes.saturating_sub(before.available_bytes)
}

/// Parses macOS `vm_stat` text output into `RawVmCounters` for fallback and cross-check tooling.
pub fn parse_vm_stat_output(
    raw: &str,
    total_bytes: u64,
    swap_used_bytes: u64,
    swap_total_bytes: u64,
) -> Option<RawVmCounters> {
    let mut page_size: u64 = 0;
    let mut internal_pages: u64 = 0;
    let mut purgeable_pages: u64 = 0;
    let mut wired_pages: u64 = 0;
    let mut compressor_pages: u64 = 0;
    let mut external_pages: u64 = 0;
    let mut free_pages: u64 = 0;
    let mut active_pages: u64 = 0;
    let mut inactive_pages: u64 = 0;
    let mut speculative_pages: u64 = 0;

    for line in raw.lines() {
        if let Some(pos) = line.find("page size of ") {
            let rest = &line[pos + "page size of ".len()..];
            if let Some(num) = rest.split_whitespace().next() {
                if let Ok(ps) = num.parse::<u64>() {
                    page_size = ps;
                }
            }
            continue;
        }
        let Some((key, val_raw)) = line.split_once(':') else {
            continue;
        };
        let cleaned = val_raw.trim().trim_end_matches('.');
        let Ok(val) = cleaned.parse::<u64>() else {
            continue;
        };
        match key.trim() {
            "Anonymous pages" => internal_pages = val,
            "Pages purgeable" => purgeable_pages = val,
            "Pages wired down" => wired_pages = val,
            "Pages occupied by compressor" => compressor_pages = val,
            "File-backed pages" => external_pages = val,
            "Pages free" => free_pages = val,
            "Pages active" => active_pages = val,
            "Pages inactive" => inactive_pages = val,
            "Pages speculative" => speculative_pages = val,
            _ => {}
        }
    }

    if page_size == 0 || total_bytes == 0 {
        return None;
    }

    Some(RawVmCounters {
        total_bytes,
        page_size,
        internal_pages,
        purgeable_pages,
        wired_pages,
        compressor_pages,
        external_pages,
        free_pages,
        active_pages,
        inactive_pages,
        speculative_pages,
        swap_used_bytes,
        swap_total_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_memory_matches_activity_monitor_formula_and_sums_to_total() {
        // 16 GiB Mac mini M4 (16384-byte Apple Silicon pages)
        let page = 16_384_u64;
        let total = 16 * 1024 * 1024 * 1024_u64; // 1,048,576 pages
        let raw = RawVmCounters {
            total_bytes: total,
            page_size: page,
            internal_pages: 420_000,   // Anonymous pages
            purgeable_pages: 20_000,   // Purgeable subset -> App = 400,000 pages
            wired_pages: 150_000,      // Wired
            compressor_pages: 100_000, // Compressed
            external_pages: 180_000,   // File-backed cache
            free_pages: 50_000,
            active_pages: 350_000,
            inactive_pages: 220_000,
            speculative_pages: 10_000,
            swap_used_bytes: 512 * 1024 * 1024,
            swap_total_bytes: 2 * 1024 * 1024 * 1024,
        };

        let m = compute_memory(&raw);
        let b = m.value().cloned().expect("expected valid memory breakdown");

        let expected_app = 400_000 * page;
        let expected_wired = 150_000 * page;
        let expected_comp = 100_000 * page;
        let expected_used = expected_app + expected_wired + expected_comp;
        let expected_avail = total - expected_used;

        assert_eq!(b.app_memory_bytes, expected_app);
        assert_eq!(b.wired_bytes, expected_wired);
        assert_eq!(b.compressed_bytes, expected_comp);
        assert_eq!(b.used_bytes, expected_used);
        assert_eq!(b.available_bytes, expected_avail);
        // Critical invariant: Used + Available MUST ALWAYS equal Total (unlike sysinfo::available_memory)
        assert_eq!(b.used_bytes + b.available_bytes, b.total_bytes);
        assert!((b.used_pct - (expected_used as f64 / total as f64) * 100.0).abs() < 1e-9);
    }

    #[test]
    fn compute_memory_rejects_zero_total_or_invalid_page_size_without_fake_zero() {
        let zero_total = RawVmCounters {
            total_bytes: 0,
            page_size: 16_384,
            ..Default::default()
        };
        assert!(compute_memory(&zero_total).is_unavailable());

        let bad_page = RawVmCounters {
            total_bytes: 16 * 1024 * 1024 * 1024,
            page_size: 0,
            ..Default::default()
        };
        assert!(compute_memory(&bad_page).is_unavailable());

        let non_pow2_page = RawVmCounters {
            total_bytes: 16 * 1024 * 1024 * 1024,
            page_size: 12_000,
            ..Default::default()
        };
        assert!(compute_memory(&non_pow2_page).is_unavailable());
    }

    #[test]
    fn compute_memory_saturates_when_purgeable_exceeds_internal_or_used_exceeds_total() {
        let total = 8 * 1024 * 1024 * 1024_u64;
        let raw = RawVmCounters {
            total_bytes: total,
            page_size: 16_384,
            internal_pages: 10_000,
            purgeable_pages: 50_000, // larger than internal -> app_pages saturates to 0
            wired_pages: 600_000,    // > total -> used clamps cleanly to total
            compressor_pages: 100_000,
            ..Default::default()
        };
        let b = compute_memory(&raw)
            .into_value()
            .expect("clamped valid breakdown");
        assert_eq!(b.app_memory_bytes, 0);
        assert_eq!(b.used_bytes, total);
        assert_eq!(b.available_bytes, 0);
        assert_eq!(b.used_pct, 100.0);
    }

    #[test]
    fn compute_reclaimed_bytes_uses_available_delta_and_never_underflows() {
        let before = MemoryBreakdown {
            total_bytes: 16_000,
            used_bytes: 12_000,
            available_bytes: 4_000,
            app_memory_bytes: 8_000,
            wired_bytes: 2_000,
            compressed_bytes: 2_000,
            cached_files_bytes: 1_000,
            used_pct: 75.0,
            swap_used_bytes: 0,
            swap_total_bytes: 0,
        };
        let after_more = MemoryBreakdown {
            available_bytes: 6_500,
            used_bytes: 9_500,
            ..before.clone()
        };
        let after_less = MemoryBreakdown {
            available_bytes: 3_000,
            used_bytes: 13_000,
            ..before.clone()
        };
        assert_eq!(compute_reclaimed_bytes(&before, &after_more), 2_500);
        assert_eq!(compute_reclaimed_bytes(&before, &after_less), 0);
    }

    #[test]
    fn parse_vm_stat_output_matches_real_apple_silicon_format() {
        let sample = "\
Mach Virtual Memory Statistics: (page size of 16384 bytes)
Pages free:                               12345.
Pages active:                            210000.
Pages inactive:                          195000.
Pages speculative:                         3000.
Pages throttled:                              0.
Pages wired down:                        140000.
Pages purgeable:                          15000.
File-backed pages:                       175000.
Anonymous pages:                         365000.
Pages occupied by compressor:             90000.
";
        let total = 16 * 1024 * 1024 * 1024_u64;
        let parsed = parse_vm_stat_output(sample, total, 0, 0).expect("parse vm_stat");
        assert_eq!(parsed.page_size, 16_384);
        assert_eq!(parsed.internal_pages, 365_000);
        assert_eq!(parsed.purgeable_pages, 15_000);
        assert_eq!(parsed.wired_pages, 140_000);
        assert_eq!(parsed.compressor_pages, 90_000);

        let b = compute_memory(&parsed).into_value().expect("breakdown");
        // (365000 - 15000 + 140000 + 90000) * 16384 = 580000 * 16384 = 9,502,720,000 bytes (~8.85 GiB)
        assert_eq!(b.used_bytes, 580_000 * 16_384);
        assert_eq!(b.available_bytes, total - b.used_bytes);
    }
}
