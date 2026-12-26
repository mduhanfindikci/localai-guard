use crate::i18n::Lang;
use exis_bench::BenchmarkResult;
use exis_core::{
    CloudSavingsEstimate, ConfigDiff, FanReading, JournalEntry, LegacyHelperAudit, MemoryBreakdown,
    Metric, ModelFitDiagnosis, OptimizationProfile, TempSensorReading,
};
use exis_providers::UnifiedModelInventory;
use serde::{Deserialize, Serialize};

/// Fixed 6-tab order required by the EXIS Engineering Manifesto:
/// `Kokpit`, `Modeller`, `AI Ayarları`, `Fan`, `Tercihler`, `Debug`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabId {
    Cockpit,
    Models,
    Tuning,
    Fan,
    Prefs,
    Debug,
}

impl TabId {
    pub const ALL: [Self; 6] = [
        Self::Cockpit,
        Self::Models,
        Self::Tuning,
        Self::Fan,
        Self::Prefs,
        Self::Debug,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Cockpit => "cockpit",
            Self::Models => "models",
            Self::Tuning => "tuning",
            Self::Fan => "fan",
            Self::Prefs => "prefs",
            Self::Debug => "debug",
        }
    }

    pub const fn i18n_key(self) -> &'static str {
        match self {
            Self::Cockpit => "tab_cockpit",
            Self::Models => "tab_models",
            Self::Tuning => "tab_tuning",
            Self::Fan => "tab_fan",
            Self::Prefs => "tab_prefs",
            Self::Debug => "tab_debug",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "models" => Self::Models,
            "tuning" => Self::Tuning,
            "fan" => Self::Fan,
            "prefs" => Self::Prefs,
            "debug" => Self::Debug,
            _ => Self::Cockpit,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "message", rename_all = "snake_case")]
pub enum LoadState {
    Loading,
    Ready,
    Empty,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnboardingScenario {
    /// Priority #1: Legacy setuid 4750/4755 fan helper found on disk.
    LegacyHelperFound,
    /// Priority #2: Verified local AI models detected across providers.
    ModelsFound,
    /// Priority #3: Clean Mac with no models yet — hardware-tailored starter recommendation.
    CleanMac,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiEngineItem {
    pub name: String,
    pub detail: String,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiProcItem {
    pub name: String,
    pub mem_bytes: u64,
    pub can_close: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPortItem {
    pub name: String,
    pub port: u16,
    pub open: bool,
    pub latency_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiSnapshotSummary {
    pub chip_name: String,
    pub memory: Metric<MemoryBreakdown>,
    pub gpu_budget_bytes: Metric<u64>,
    pub gpu_utilization_pct: Metric<f64>,
    pub cpu_temp_c: Metric<f64>,
    pub gpu_temp_c: Metric<f64>,
    pub mem_pressure: String,
    pub ssd_avail_bytes: u64,
    pub ssd_total_bytes: u64,
    pub fans: Vec<FanReading>,
    pub sensors: Vec<TempSensorReading>,
    pub legacy_helper: LegacyHelperAudit,
    pub engines: Vec<UiEngineItem>,
    pub loaded_models: Vec<(String, u64)>,
    #[serde(default)]
    pub installed_ollama_models: Vec<String>,
    pub top_procs: Vec<UiProcItem>,
    pub cleanable_apps: Vec<UiProcItem>,
    pub ports: Vec<UiPortItem>,
    pub launch_at_login: bool,
    pub debug_report: String,
    pub updated_time_str: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiOllamaTuning {
    pub flash_attention: bool,
    pub kv_cache_type: String,
    pub keep_alive: String,
    pub max_loaded_models: String,
    pub num_parallel: String,
    pub has_plist_backup: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiPrefsView {
    pub theme: String,
    pub refresh_secs: u64,
    pub temp_unit_f: bool,
    pub temp_precise: bool,
    pub hide_system_procs: bool,
    pub show_dock_icon: bool,
    pub bar_show_ram: bool,
    pub bar_show_temp: bool,
    pub bar_show_fan: bool,
    pub bar_show_ai: bool,
    pub swap_alert_gb: f64,
}

impl Default for UiPrefsView {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            refresh_secs: 3,
            temp_unit_f: false,
            temp_precise: true,
            hide_system_procs: true,
            show_dock_icon: false,
            bar_show_ram: true,
            bar_show_temp: true,
            bar_show_fan: false,
            bar_show_ai: false,
            swap_alert_gb: 1.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiThermalProfile {
    pub id: String,
    pub name: String,
    pub mode: String,
    pub fixed_rpm: u32,
    pub sensor_name: String,
    pub start_temp: f64,
    pub max_temp: f64,
    pub builtin: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiThermalSettings {
    pub active_profile_id: String,
    pub auto_switch_mode: String,
    pub thermal_guard_enabled: bool,
    pub thermal_guard_mode: String,
    pub profiles: Vec<UiThermalProfile>,
}

impl Default for UiThermalSettings {
    fn default() -> Self {
        Self {
            active_profile_id: "auto".into(),
            auto_switch_mode: "off".into(),
            thermal_guard_enabled: true,
            thermal_guard_mode: "soft".into(),
            profiles: vec![
                UiThermalProfile {
                    id: "auto".into(),
                    name: "Automatic (macOS)".into(),
                    mode: "auto".into(),
                    fixed_rpm: 1000,
                    sensor_name: "CPU Core Average".into(),
                    start_temp: 55.0,
                    max_temp: 82.0,
                    builtin: true,
                },
                UiThermalProfile {
                    id: "quiet".into(),
                    name: "Quiet Target (1500 RPM)".into(),
                    mode: "fixed".into(),
                    fixed_rpm: 1500,
                    sensor_name: "CPU Core Average".into(),
                    start_temp: 55.0,
                    max_temp: 82.0,
                    builtin: true,
                },
                UiThermalProfile {
                    id: "ai_cool".into(),
                    name: "Balanced AI Curve (52–78 °C)".into(),
                    mode: "sensor".into(),
                    fixed_rpm: 3000,
                    sensor_name: "CPU Core Average".into(),
                    start_temp: 52.0,
                    max_temp: 78.0,
                    builtin: true,
                },
                UiThermalProfile {
                    id: "max".into(),
                    name: "Performance Ceiling (Max)".into(),
                    mode: "fixed".into(),
                    fixed_rpm: 4900,
                    sensor_name: "CPU Core Average".into(),
                    start_temp: 50.0,
                    max_temp: 75.0,
                    builtin: true,
                },
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiRenderInput {
    pub lang: Lang,
    pub app_version: String,
    pub active_tab: TabId,
    pub show_onboarding: bool,
    pub load_state: LoadState,
    pub snapshot: Option<UiSnapshotSummary>,
    pub inventory: Option<UnifiedModelInventory>,
    pub selected_model_idx: Option<usize>,
    pub fit_diagnosis: Option<ModelFitDiagnosis>,
    pub profiles: Vec<OptimizationProfile>,
    #[serde(default)]
    pub selected_profile_idx: Option<usize>,
    #[serde(default)]
    pub selected_bench_model: Option<String>,
    #[serde(default)]
    pub bench_running: bool,
    pub bench_before: Option<BenchmarkResult>,
    pub bench_after: Option<BenchmarkResult>,
    pub ollama_tuning: Option<UiOllamaTuning>,
    pub pending_diff: Option<ConfigDiff>,
    /// Only currently active (un-reverted) transactions eligible for undo/restore.
    pub journal: Vec<JournalEntry>,
    /// Reverted / historical entries count (for optional archive & prune).
    #[serde(default)]
    pub archived_journal_count: usize,
    pub cloud_savings: Option<CloudSavingsEstimate>,
    pub status_message: Option<String>,
    pub prefs: UiPrefsView,
    #[serde(default)]
    pub thermal_settings: UiThermalSettings,
}

impl UiRenderInput {
    /// Strict onboarding priority: Scenario A (Legacy 4750 security alert) > Scenario B (Models found) > Scenario C (Clean Mac).
    pub fn onboarding_scenario(&self) -> OnboardingScenario {
        if self
            .snapshot
            .as_ref()
            .is_some_and(|s| s.legacy_helper.present)
        {
            return OnboardingScenario::LegacyHelperFound;
        }
        if self
            .inventory
            .as_ref()
            .is_some_and(|inv| !inv.models.is_empty())
        {
            return OnboardingScenario::ModelsFound;
        }
        OnboardingScenario::CleanMac
    }
}
