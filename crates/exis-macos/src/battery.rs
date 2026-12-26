use exis_core::{BatteryHealth, Metric};
use std::process::Command;

/// Pure parser for `/usr/sbin/ioreg -rn AppleSmartBattery` output.
/// Returns `Metric::Unsupported` cleanly on desktop Macs (Mac mini / Studio / Pro) that have no battery.
pub fn parse_ioreg_battery_output(raw: &str) -> Metric<BatteryHealth> {
    if !raw.contains("AppleSmartBattery") && !raw.contains("CycleCount") {
        return Metric::Unsupported;
    }

    let extract_u64 = |key: &str| -> Option<u64> {
        let quoted = format!("\"{key}\" =");
        for line in raw.lines() {
            if let Some(pos) = line.find(&quoted) {
                let rest = line[pos + quoted.len()..].trim();
                let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(v) = digits.parse::<u64>() {
                    return Some(v);
                }
            }
        }
        None
    };

    let extract_bool = |key: &str| -> Option<bool> {
        let quoted = format!("\"{key}\" =");
        for line in raw.lines() {
            if let Some(pos) = line.find(&quoted) {
                let rest = line[pos + quoted.len()..].trim();
                if rest.starts_with("Yes") || rest.starts_with("true") {
                    return Some(true);
                }
                if rest.starts_with("No") || rest.starts_with("false") {
                    return Some(false);
                }
            }
        }
        None
    };

    let Some(cycle_count) = extract_u64("CycleCount").map(|v| v as u32) else {
        return Metric::Unavailable("AppleSmartBattery CycleCount okunamadı".into());
    };

    // Apple Silicon MacBooks expose AppleRawMaxCapacity & DesignCapacity (mAh) AND MaxCapacity (%).
    let raw_max = extract_u64("AppleRawMaxCapacity");
    let design = extract_u64("DesignCapacity");
    let max_cap_pct = match (raw_max, design) {
        (Some(m), Some(d)) if d > 0 => {
            (((m as f64 / d as f64) * 1000.0).round() / 10.0).clamp(0.0, 105.0)
        }
        _ => match extract_u64("MaxCapacity") {
            Some(v) if v <= 105 => v as f64,
            _ => return Metric::Unavailable("Pil maksimum kapasitesi okunamadı".into()),
        },
    };

    let current_pct = extract_u64("CurrentCapacity")
        .map(|v| v.min(100) as u8)
        .unwrap_or(0);
    let is_charging = extract_bool("IsCharging").unwrap_or(false);
    let external_connected = extract_bool("ExternalConnected").unwrap_or(false);

    // Optional adapter wattage inside `"AdapterDetails" = {..."Watts"=70...}`
    let adapter_watts = raw.lines().find_map(|line| {
        if !line.contains("\"AdapterDetails\"") {
            return None;
        }
        let pos = line.find("\"Watts\"=")?;
        let rest = &line[pos + "\"Watts\"=".len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse::<u32>().ok().filter(|&w| w > 0 && w <= 300)
    });

    Metric::Value(BatteryHealth {
        cycle_count,
        max_capacity_pct: max_cap_pct,
        current_charge_pct: current_pct,
        is_charging,
        external_connected,
        adapter_watts,
    })
}

/// Reads MacBook battery health via SIP-protected `/usr/sbin/ioreg -rn AppleSmartBattery`.
pub fn read_battery_health() -> Metric<BatteryHealth> {
    #[cfg(target_os = "macos")]
    {
        match Command::new("/usr/sbin/ioreg")
            .args(["-rn", "AppleSmartBattery"])
            .output()
        {
            Ok(out) if out.status.success() => {
                parse_ioreg_battery_output(&String::from_utf8_lossy(&out.stdout))
            }
            _ => Metric::Unavailable("ioreg AppleSmartBattery çalıştırılamadı".into()),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Metric::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_mac_mini_reports_unsupported_never_fake_zero() {
        assert_eq!(parse_ioreg_battery_output(""), Metric::Unsupported);
        assert_eq!(parse_ioreg_battery_output("+-o Root"), Metric::Unsupported);
    }

    #[test]
    fn macbook_apple_smart_battery_parses_cycles_health_and_watts() {
        let sample = r#"
+-o AppleSmartBattery  <class AppleSmartBattery>
    {
      "CycleCount" = 142
      "AppleRawMaxCapacity" = 4850
      "DesignCapacity" = 5100
      "CurrentCapacity" = 84
      "IsCharging" = Yes
      "ExternalConnected" = Yes
      "AdapterDetails" = {"Watts"=70,"Current"=3500}
    }
"#;
        let m = parse_ioreg_battery_output(sample);
        let b = m.value().expect("battery value");
        assert_eq!(b.cycle_count, 142);
        assert!((b.max_capacity_pct - 95.1).abs() < 0.2);
        assert_eq!(b.current_charge_pct, 84);
        assert!(b.is_charging);
        assert_eq!(b.adapter_watts, Some(70));
    }
}
