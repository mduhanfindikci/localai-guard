use exis_core::{ConfigDiff, LaunchAgentItem, TransactionEngine};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn current_uid_str() -> String {
    Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "501".into())
}

fn read_disabled_labels_from_str(raw: &str) -> BTreeSet<String> {
    let mut disabled = BTreeSet::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.ends_with("=> disabled") || trimmed.ends_with("=> true") {
            if let Some(first_q) = trimmed.find('"') {
                let rest = &trimmed[first_q + 1..];
                if let Some(end_q) = rest.find('"') {
                    disabled.insert(rest[..end_q].to_string());
                }
            }
        }
    }
    disabled
}

fn query_disabled_labels() -> BTreeSet<String> {
    let domain = format!("gui/{}", current_uid_str());
    Command::new("/bin/launchctl")
        .args(["print-disabled", &domain])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| read_disabled_labels_from_str(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

fn plistbuddy_read(plist: &Path, key: &str) -> Option<String> {
    let p = plist.to_string_lossy().to_string();
    let cmd = format!("Print :{key}");
    Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", &cmd, &p])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Scans ONLY user-owned `~/Library/LaunchAgents/*.plist` (never touches SIP `/System/Library`).
pub fn list_user_launch_agents(home: &Path) -> Vec<LaunchAgentItem> {
    let dir = home.join("Library/LaunchAgents");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let disabled_set = query_disabled_labels();
    let mut items = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("plist") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() || meta.file_type().is_symlink() {
            continue;
        }
        let label = plistbuddy_read(&path, "Label").unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string()
        });
        let program = plistbuddy_read(&path, "Program")
            .or_else(|| plistbuddy_read(&path, "ProgramArguments:0"))
            .unwrap_or_else(|| "(belirtilmemiş)".into());
        let run_at_load = plistbuddy_read(&path, "RunAtLoad")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(false);
        let plist_disabled = plistbuddy_read(&path, "Disabled")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(false);
        let disabled = disabled_set.contains(&label) || plist_disabled;
        let is_exis = label == "com.mduhanfindikci.exis";

        items.push(LaunchAgentItem {
            label,
            plist_path: path.to_string_lossy().to_string(),
            program,
            run_at_load,
            disabled,
            is_exis,
        });
    }

    items.sort_by_key(|a| a.label.to_lowercase());
    items
}

/// Safely enables or disables a verified user LaunchAgent inside `~/Library/LaunchAgents`,
/// recording a reversible SHA-256 snapshot entry in EXIS's `TransactionEngine`.
pub fn toggle_user_launch_agent(
    home: &Path,
    plist_path_raw: &str,
    enable: bool,
    confirmed: bool,
    tx_engine: &TransactionEngine,
) -> Result<LaunchAgentItem, String> {
    if !confirmed {
        return Err("Başlangıç öğesini değiştirmek için açık kullanıcı onayı gereklidir.".into());
    }
    let agents_dir = fs::canonicalize(home.join("Library/LaunchAgents"))
        .map_err(|_| "~/Library/LaunchAgents dizini bulunamadı.".to_string())?;
    let target = PathBuf::from(plist_path_raw);
    let meta = fs::symlink_metadata(&target)
        .map_err(|_| "Seçilen LaunchAgent plist dosyası bulunamadı.".to_string())?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err("Güvenlik ihlali: sembolik bağ hedefleri reddedilir.".into());
    }
    let canonical =
        fs::canonicalize(&target).map_err(|e| format!("Plist yolu doğrulanamadı: {e}"))?;
    if !canonical.starts_with(&agents_dir)
        || canonical.extension().and_then(|e| e.to_str()) != Some("plist")
    {
        return Err(
            "Güvenlik ihlali: yalnızca ~/Library/LaunchAgents/*.plist dosyaları yönetilebilir."
                .into(),
        );
    }

    let label = plistbuddy_read(&canonical, "Label")
        .ok_or_else(|| "Plist içinde Label alanı okunamadı.".to_string())?;
    if label.starts_with("com.apple.") {
        return Err("Apple sistem servisleri bu ekrandan değiştirilemez.".into());
    }

    let domain = format!("gui/{}", current_uid_str());
    let service = format!("{domain}/{label}");
    let p_str = canonical.to_string_lossy().to_string();

    // Record auditable state change in TransactionEngine (keeping plist bytes unchanged while toggling launchctl domain)
    let state_file = tx_engine
        .backups_dir()
        .parent()
        .unwrap_or_else(|| tx_engine.backups_dir())
        .join("launch-agents-state.json");
    let mut old_map: BTreeMap<String, String> = fs::read_to_string(&state_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let mut new_map = old_map.clone();
    old_map
        .entry(label.clone())
        .or_insert_with(|| if enable { "disabled" } else { "enabled" }.into());
    new_map.insert(
        label.clone(),
        if enable { "enabled" } else { "disabled" }.into(),
    );
    let diff = ConfigDiff::from_maps(
        state_file.to_string_lossy().to_string(),
        format!(
            "Başlangıç öğesi {}: {}",
            if enable {
                "etkinleştirildi"
            } else {
                "kapatıldı"
            },
            label
        ),
        &old_map,
        &new_map,
    );
    let new_bytes =
        serde_json::to_vec_pretty(&new_map).map_err(|e| format!("Durum serileştirilemedi: {e}"))?;

    tx_engine.apply_atomic_with_health(&state_file, &new_bytes, &diff, 0o600, || {
        if enable {
            let _ = Command::new("/bin/launchctl")
                .args(["enable", &service])
                .output();
            let _ = Command::new("/bin/launchctl")
                .args(["bootstrap", &domain, &p_str])
                .output();
        } else {
            let _ = Command::new("/bin/launchctl")
                .args(["bootout", &domain, &p_str])
                .output();
            let _ = Command::new("/bin/launchctl")
                .args(["disable", &service])
                .output();
        }
        Ok(())
    })?;

    list_user_launch_agents(home)
        .into_iter()
        .find(|i| i.label == label)
        .ok_or_else(|| "Güncellenen LaunchAgent listelenemedi.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_parser_recognizes_both_launchctl_formats() {
        let sample = r#"disabled services = {
    "com.example.updater" => disabled
    "com.other.helper" => true
    "com.active.app" => enabled
}"#;
        let set = read_disabled_labels_from_str(sample);
        assert!(set.contains("com.example.updater"));
        assert!(set.contains("com.other.helper"));
        assert!(!set.contains("com.active.app"));
    }

    #[test]
    fn toggle_rejects_unconfirmed_and_outside_launch_agents_dir() {
        let fake_home = std::env::temp_dir().join(format!("exis-la-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&fake_home);
        fs::create_dir_all(fake_home.join("Library/LaunchAgents")).expect("mkdir");
        let engine =
            TransactionEngine::new(fake_home.join("backups"), fake_home.join("journal.jsonl"));

        assert!(toggle_user_launch_agent(&fake_home, "/etc/hosts", false, false, &engine).is_err());
        assert!(toggle_user_launch_agent(&fake_home, "/etc/hosts", false, true, &engine).is_err());

        let _ = fs::remove_dir_all(&fake_home);
    }
}
