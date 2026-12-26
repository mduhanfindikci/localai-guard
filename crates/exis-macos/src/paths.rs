use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Single source of truth for every filesystem location created or managed by EXIS.
/// Used identically by runtime configuration, transaction backups, and the Zero-Leftover Uninstaller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExisPaths {
    pub config_dir: PathBuf,
    pub config_file: PathBuf,
    pub legacy_config_dir: PathBuf,
    pub legacy_config_file: PathBuf,
    pub app_support_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub journal_file: PathBuf,
    pub caches_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub preferences_plist: PathBuf,
    pub launch_agent_plist: PathBuf,
    pub app_bundle: PathBuf,
    pub legacy_fan_helper_dir: PathBuf,
    pub legacy_fan_helper_path: PathBuf,
    pub keychain_service: String,
}

impl ExisPaths {
    pub fn from_home(home: &Path) -> Self {
        let config_dir = home.join(".config").join("exis");
        let legacy_config_dir = home.join(".config").join("localai-guard");
        let app_support_dir = home
            .join("Library")
            .join("Application Support")
            .join("com.mduhanfindikci.exis");
        Self {
            config_file: config_dir.join("config.json"),
            config_dir,
            legacy_config_file: legacy_config_dir.join("config.json"),
            legacy_config_dir,
            backups_dir: app_support_dir.join("backups"),
            journal_file: app_support_dir.join("journal.jsonl"),
            app_support_dir,
            caches_dir: home
                .join("Library")
                .join("Caches")
                .join("com.mduhanfindikci.exis"),
            logs_dir: home.join("Library").join("Logs").join("EXIS"),
            preferences_plist: home
                .join("Library")
                .join("Preferences")
                .join("com.mduhanfindikci.exis.plist"),
            launch_agent_plist: home
                .join("Library")
                .join("LaunchAgents")
                .join("com.mduhanfindikci.exis.plist"),
            app_bundle: PathBuf::from("/Applications/EXIS.app"),
            legacy_fan_helper_dir: PathBuf::from("/Library/Application Support/EXIS"),
            legacy_fan_helper_path: PathBuf::from(crate::legacy_helper::HELPER_INSTALL_PATH),
            keychain_service: "com.mduhanfindikci.exis".into(),
        }
    }

    pub fn current() -> Option<Self> {
        let home = std::env::var_os("HOME")?;
        if home.is_empty() {
            return None;
        }
        Some(Self::from_home(Path::new(&home)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exis_paths_defines_all_owned_locations_consistently() {
        let p = ExisPaths::from_home(Path::new("/Users/tester"));
        assert_eq!(
            p.config_file,
            PathBuf::from("/Users/tester/.config/exis/config.json")
        );
        assert_eq!(
            p.backups_dir,
            PathBuf::from(
                "/Users/tester/Library/Application Support/com.mduhanfindikci.exis/backups"
            )
        );
        assert_eq!(
            p.journal_file,
            PathBuf::from(
                "/Users/tester/Library/Application Support/com.mduhanfindikci.exis/journal.jsonl"
            )
        );
        assert_eq!(
            p.launch_agent_plist,
            PathBuf::from("/Users/tester/Library/LaunchAgents/com.mduhanfindikci.exis.plist")
        );
        assert_eq!(
            p.legacy_fan_helper_path,
            PathBuf::from("/Library/Application Support/EXIS/exis-fan-helper")
        );
    }
}
