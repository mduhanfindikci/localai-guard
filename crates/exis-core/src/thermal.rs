use crate::Metric;
use serde::{Deserialize, Serialize};

/// Pure-Rust representation of a runtime-discovered thermal sensor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TempSensorReading {
    pub name: String,
    pub category: String,
    pub icon: String,
    pub temp_c: Metric<f64>,
}

/// Pure-Rust representation of a runtime-discovered hardware fan.
/// Uses `Metric<u32>` so unreadable registers never fall back to fake `0` / `1000` / `4900` values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanReading {
    pub name: String,
    pub current_rpm: Metric<u32>,
    pub min_rpm: Metric<u32>,
    pub max_rpm: Metric<u32>,
}

/// Runtime-discovered thermal capabilities (zero hardcoded chip-model branches).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThermalCapabilities {
    pub has_fans: bool,
    pub fan_count: usize,
    pub sensor_count: usize,
    pub passive_cooling: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegacyHelperAudit {
    pub present: bool,
    pub path: String,
    pub is_symlink: bool,
    pub is_regular_file: bool,
    pub owner_uid: Option<u32>,
    pub group_gid: Option<u32>,
    pub mode_octal: Option<String>,
    pub is_setuid: bool,
    pub parent_dir_safe: bool,
    pub can_restore_auto: bool,
    pub status_code: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmcTempBucket {
    Airport,
    MemProx,
    Ssd,
    EffCore,
    PerfCore,
    GpuCluster,
    Pmu,
}

pub fn fourcc(k: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*k)
}

/// Dynamic SMC FourCC prefix classification — works across M1, M2, M3, M4, M5+
/// without hardcoding chip names or core counts.
pub fn classify_smc_temp_key(key: &[u8; 4]) -> Option<SmcTempBucket> {
    match key {
        b"TW0P" | b"TW0p" => Some(SmcTempBucket::Airport),
        b"Tm0P" | b"Tm0p" => Some(SmcTempBucket::MemProx),
        [b'T', b'H', _, _] => Some(SmcTempBucket::Ssd),
        [b'T', b'e', _, _] => Some(SmcTempBucket::EffCore),
        [b'T', b'p', _, _] => Some(SmcTempBucket::PerfCore),
        [b'T', b'g', _, _] => Some(SmcTempBucket::GpuCluster),
        [b'T', b'P', _, _] | [b'T', b'V', _, _] => Some(SmcTempBucket::Pmu),
        _ => None,
    }
}

/// Decodes AppleSMC `flt ` or `sp78` temperature payloads, rejecting NaN and out-of-range noise.
pub fn decode_smc_temp(bytes: &[u8; 32], size: u32, dtype: u32) -> Option<f64> {
    let val = if dtype == fourcc(b"flt ") && size >= 4 {
        f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64
    } else if dtype == fourcc(b"sp78") && size >= 2 {
        (i16::from_be_bytes([bytes[0], bytes[1]]) as f64) / 256.0
    } else {
        return None;
    };
    if val.is_finite() && (12.0..=115.0).contains(&val) {
        Some((val * 10.0).round() / 10.0)
    } else {
        None
    }
}

/// Decodes AppleSMC `flt ` or `fpe2` fan RPM payloads without inventing fake `0` fallbacks.
pub fn decode_smc_fan_rpm(bytes: &[u8; 32], size: u32, dtype: u32) -> Option<u32> {
    if dtype == fourcc(b"flt ") && size >= 4 {
        let v = f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if v.is_finite() && (0.0..=20_000.0).contains(&v) {
            return Some(v.round() as u32);
        }
    } else if dtype == fourcc(b"fpe2") && size >= 2 {
        let v = (u16::from_be_bytes([bytes[0], bytes[1]]) as f32 / 4.0).round() as u32;
        if v <= 20_000 {
            return Some(v);
        }
    }
    None
}

/// Pure-Rust runtime sensor list assembler so fanless Macs, unknown future Apple Silicon chips
/// (M5+), and missing SMC buckets never panic and never emit fake `0 °C` values.
#[derive(Clone, Debug, Default)]
pub struct DiscoveredTempSamples {
    pub airport: Option<f64>,
    pub mem_prox: Option<f64>,
    pub eff_cores: Vec<f64>,
    pub perf_cores: Vec<f64>,
    pub gpu_clusters: Vec<f64>,
    pub pmu_temps: Vec<f64>,
    pub ssd_temps: Vec<f64>,
    pub hid_pmu_avg: Option<f64>,
    pub hid_nand_avg: Option<f64>,
    pub ssd_label: String,
    /// Real physical Efficiency core count from `sysctl hw.perflevel1.physicalcpu` (when known).
    pub max_eff_cores: Option<usize>,
    /// Real physical Performance core count from `sysctl hw.perflevel0.physicalcpu` (when known).
    pub max_perf_cores: Option<usize>,
}

pub fn build_runtime_sensor_readings(samples: &DiscoveredTempSamples) -> Vec<TempSensorReading> {
    let round1 = |v: f64| (v * 10.0).round() / 10.0;
    let avg_opt = |v: &[f64]| -> Option<f64> {
        let valid: Vec<f64> = v
            .iter()
            .copied()
            .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
            .collect();
        if valid.is_empty() {
            None
        } else {
            Some(round1(valid.iter().sum::<f64>() / valid.len() as f64))
        }
    };

    let mut list = Vec::new();

    if let Some(t) = samples
        .airport
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
    {
        list.push(TempSensorReading {
            name: "Airport Proximity".into(),
            category: "Sistem".into(),
            icon: "wifi".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }

    let eff_limit = samples.max_eff_cores.unwrap_or(16).min(16);
    let perf_limit = samples.max_perf_cores.unwrap_or(24).min(24);

    let mut all_cpu = Vec::with_capacity(samples.eff_cores.len() + samples.perf_cores.len());
    all_cpu.extend_from_slice(&samples.eff_cores);
    all_cpu.extend_from_slice(&samples.perf_cores);
    if let Some(avg_c) = avg_opt(&all_cpu).or(samples.hid_pmu_avg) {
        list.push(TempSensorReading {
            name: "CPU Core Average".into(),
            category: "CPU".into(),
            icon: "cpu".into(),
            temp_c: Metric::Value(avg_c),
        });
    }
    if let Some(peak_c) = all_cpu
        .iter()
        .copied()
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
        .fold(None, |acc: Option<f64>, v| {
            Some(acc.map_or(v, |cur| cur.max(v)))
        })
    {
        list.push(TempSensorReading {
            name: "CPU Die Peak".into(),
            category: "CPU".into(),
            icon: "cpu".into(),
            temp_c: Metric::Value(round1(peak_c)),
        });
    }
    for (i, t) in samples
        .eff_cores
        .iter()
        .copied()
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
        .take(eff_limit)
        .enumerate()
    {
        list.push(TempSensorReading {
            name: format!("CPU Efficiency Core {}", i + 1),
            category: "CPU".into(),
            icon: "cpu".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }
    for (i, t) in samples
        .perf_cores
        .iter()
        .copied()
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
        .take(perf_limit)
        .enumerate()
    {
        list.push(TempSensorReading {
            name: format!("CPU Performance Core {}", i + 1),
            category: "CPU".into(),
            icon: "cpu".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }

    if let Some(avg_g) = avg_opt(&samples.gpu_clusters) {
        list.push(TempSensorReading {
            name: "GPU Cluster Average".into(),
            category: "GPU".into(),
            icon: "gpu".into(),
            temp_c: Metric::Value(avg_g),
        });
    }
    for (i, t) in samples
        .gpu_clusters
        .iter()
        .copied()
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
        .take(8)
        .enumerate()
    {
        list.push(TempSensorReading {
            name: format!("GPU Cluster {}", i + 1),
            category: "GPU".into(),
            icon: "gpu".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }

    if let Some(t) = samples
        .mem_prox
        .filter(|t| t.is_finite() && (12.0..=115.0).contains(t))
    {
        list.push(TempSensorReading {
            name: "Memory Proximity".into(),
            category: "Sistem".into(),
            icon: "mem".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }
    if let Some(t) = avg_opt(&samples.pmu_temps).or(samples.hid_pmu_avg) {
        list.push(TempSensorReading {
            name: "Power Manager Die Average".into(),
            category: "Sistem".into(),
            icon: "power".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }

    if let Some(t) = avg_opt(&samples.ssd_temps).or(samples.hid_nand_avg) {
        let label = if samples.ssd_label.trim().is_empty() {
            "APPLE SSD".to_string()
        } else {
            samples.ssd_label.clone()
        };
        list.push(TempSensorReading {
            name: label,
            category: "Disk Sürücüleri".into(),
            icon: "ssd".into(),
            temp_c: Metric::Value(round1(t)),
        });
    }

    list
}

/// Builds runtime `FanReading` entries from raw optional SMC readings without fake `0`/`1000`/`4900` defaults.
pub fn build_runtime_fan_readings(
    raw_fans: &[(Option<u32>, Option<u32>, Option<u32>)],
) -> (Vec<FanReading>, ThermalCapabilities) {
    let count = raw_fans.len();
    let mut fans = Vec::with_capacity(count);
    for (idx, (cur, min, max)) in raw_fans.iter().enumerate() {
        let name = if count == 1 {
            "Exhaust".into()
        } else if idx == 0 {
            "Left Fan".into()
        } else if count == 2 && idx == 1 {
            "Right Fan".into()
        } else {
            format!("Fan {}", idx + 1)
        };
        fans.push(FanReading {
            name,
            current_rpm: match cur {
                Some(v) => Metric::Value(*v),
                None => Metric::Unavailable(format!("AppleSMC F{idx}Ac okunamadı")),
            },
            min_rpm: match min {
                Some(v) => Metric::Value(*v),
                None => Metric::Unavailable(format!("AppleSMC F{idx}Mn okunamadı")),
            },
            max_rpm: match max {
                Some(v) => Metric::Value(*v),
                None => Metric::Unavailable(format!("AppleSMC F{idx}Mx okunamadı")),
            },
        });
    }
    let caps = ThermalCapabilities {
        has_fans: count > 0,
        fan_count: count,
        sensor_count: 0,
        passive_cooling: count == 0,
    };
    (fans, caps)
}

/// Computes primary fan RPM as `Metric<u32>`:
/// - Fanless Mac (`fans.is_empty()`): `Metric::Unsupported`
/// - Fan present: returns first fan's `current_rpm` (`Value` or `Unavailable`, never fake `0`).
pub fn primary_fan_rpm_metric(fans: &[FanReading]) -> Metric<u32> {
    match fans.first() {
        None => Metric::Unsupported,
        Some(f) => f.current_rpm.clone(),
    }
}

/// Classifies metadata of a legacy setuid fan helper file on disk.
pub fn classify_legacy_helper_meta(
    is_symlink: bool,
    is_regular_file: bool,
    owner_uid: Option<u32>,
    mode_bits: Option<u32>,
    parent_dir_safe: bool,
) -> (bool, bool, &'static str) {
    if is_symlink {
        return (false, false, "symlink_tampered");
    }
    if !is_regular_file {
        return (false, false, "unsafe_permissions");
    }
    let Some(mode) = mode_bits else {
        return (false, false, "unsafe_permissions");
    };
    let perm = mode & 0o7777;
    let is_setuid = (perm & 0o4000) != 0;
    let no_group_or_world_write = (perm & 0o022) == 0;
    if owner_uid == Some(0) && is_setuid && no_group_or_world_write && parent_dir_safe {
        let code = if perm == 0o4750 {
            "legacy_setuid_4750"
        } else if perm == 0o4755 {
            "legacy_setuid_4755"
        } else {
            "legacy_setuid_other"
        };
        (true, true, code)
    } else {
        (is_setuid, false, "unsafe_permissions")
    }
}

/// Recovery-only allowlist for invoking an already-installed legacy fan helper.
/// Manual speed writes (`set`) and watchdog (`watch`) are unconditionally rejected.
pub fn is_fan_helper_arg_allowed(args: &[&str]) -> bool {
    match args {
        ["auto-all"] => true,
        ["auto", idx] => idx.parse::<u8>().is_ok_and(|i| i < 4),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fanless_macbook_air_reports_passive_cooling_and_unsupported_rpm() {
        let (fans, caps) = build_runtime_fan_readings(&[]);
        assert!(fans.is_empty());
        assert!(!caps.has_fans);
        assert!(caps.passive_cooling);
        assert_eq!(primary_fan_rpm_metric(&fans), Metric::Unsupported);
    }

    #[test]
    fn unreadable_fan_registers_report_unavailable_instead_of_fake_zero_or_1000() {
        let (fans, caps) = build_runtime_fan_readings(&[(None, None, Some(4900))]);
        assert!(caps.has_fans);
        assert!(!caps.passive_cooling);
        assert_eq!(fans.len(), 1);
        assert!(fans[0].current_rpm.is_unavailable());
        assert!(fans[0].min_rpm.is_unavailable());
        assert_eq!(fans[0].max_rpm, Metric::Value(4900));
        assert!(primary_fan_rpm_metric(&fans).is_unavailable());
    }

    #[test]
    fn future_apple_silicon_unknown_keys_and_large_core_counts_never_panic() {
        assert_eq!(classify_smc_temp_key(b"ZZ99"), None);
        assert_eq!(
            classify_smc_temp_key(b"Tp1f"),
            Some(SmcTempBucket::PerfCore)
        );
        assert_eq!(classify_smc_temp_key(b"Te09"), Some(SmcTempBucket::EffCore));
        assert_eq!(
            classify_smc_temp_key(b"Tg0d"),
            Some(SmcTempBucket::GpuCluster)
        );

        let samples = DiscoveredTempSamples {
            eff_cores: vec![38.2, 39.1, f64::NAN, 0.0, 40.0, 41.0, 42.0, 43.0, 44.0],
            perf_cores: vec![45.0; 28], // extra SMC die sensors beyond physical cores
            gpu_clusters: vec![42.5, 43.5],
            ssd_label: String::new(),
            max_eff_cores: Some(6),
            max_perf_cores: Some(4),
            ..Default::default()
        };
        let sensors = build_runtime_sensor_readings(&samples);
        assert!(sensors.iter().any(|s| s.name == "CPU Core Average"));
        assert!(sensors.iter().any(|s| s.name == "CPU Die Peak"));
        assert!(sensors.iter().any(|s| s.name == "GPU Cluster Average"));
        assert_eq!(
            sensors
                .iter()
                .filter(|s| s.name.starts_with("CPU Performance Core "))
                .count(),
            4
        );
        assert_eq!(
            sensors
                .iter()
                .filter(|s| s.name.starts_with("CPU Efficiency Core "))
                .count(),
            6
        );
        // Corrupt NaN / 0.0 values are filtered out, never emitted as 0 C
        for s in &sensors {
            let v = s.temp_c.copied_value().expect("valid temp value");
            assert!((12.0..=115.0).contains(&v));
        }
    }

    #[test]
    fn decode_smc_fan_rpm_rejects_corrupt_and_unsupported_types() {
        let mut flt = [0u8; 32];
        flt[..4].copy_from_slice(&1450.2_f32.to_le_bytes());
        assert_eq!(decode_smc_fan_rpm(&flt, 4, fourcc(b"flt ")), Some(1450));

        flt[..4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(decode_smc_fan_rpm(&flt, 4, fourcc(b"flt ")), None);

        let mut fpe2 = [0u8; 32];
        fpe2[..2].copy_from_slice(&(2200_u16 << 2).to_be_bytes());
        assert_eq!(decode_smc_fan_rpm(&fpe2, 2, fourcc(b"fpe2")), Some(2200));

        assert_eq!(decode_smc_fan_rpm(&fpe2, 2, fourcc(b"ui16")), None);
    }

    #[test]
    fn legacy_helper_classifier_and_recovery_allowlist_fail_closed() {
        assert_eq!(
            classify_legacy_helper_meta(false, true, Some(0), Some(0o4750), true),
            (true, true, "legacy_setuid_4750")
        );
        assert_eq!(
            classify_legacy_helper_meta(false, true, Some(0), Some(0o4755), true),
            (true, true, "legacy_setuid_4755")
        );
        assert_eq!(
            classify_legacy_helper_meta(true, false, Some(0), Some(0o4750), true),
            (false, false, "symlink_tampered")
        );
        assert!(is_fan_helper_arg_allowed(&["auto-all"]));
        assert!(is_fan_helper_arg_allowed(&["auto", "0"]));
        assert!(!is_fan_helper_arg_allowed(&["set", "0", "2000"]));
        assert!(!is_fan_helper_arg_allowed(&["watch", "123", "10000"]));
    }
}
