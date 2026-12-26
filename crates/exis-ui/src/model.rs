use crate::i18n::Lang;
use exis_bench::BenchmarkResult;
use exis_core::{
    AppLeftoverPlan, BatteryHealth, CloudSavingsEstimate, ConfigDiff, JournalEntry,
    LaunchAgentItem, LegacyHelperAudit, MemoryBreakdown, Metric, ModelFitDiagnosis,
    OptimizationProfile, StorageOverview, TelemetryHistory, TempSensorReading,
};
use exis_providers::UnifiedModelInventory;
use serde::{Deserialize, Serialize};

/// Clean 6-tab Zero-Root Flagship Suite navigation (`Fan` completely removed):
/// `Kokpit`, `Modeller`, `Depolama`, `AI Ayarları`, `Sistem`, `Debug`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabId {
    Cockpit,
    Models,
    Storage,
    Tuning,
    System,
    Debug,
}

impl TabId {
    pub const ALL: [Self; 6] = [
        Self::Cockpit,
        Self::Models,
        Self::Storage,
        Self::Tuning,
        Self::System,
        Self::Debug,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Cockpit => "cockpit",
            Self::Models => "models",
            Self::Storage => "storage",
            Self::Tuning => "tuning",
            Self::System => "system",
            Self::Debug => "debug",
        }
    }

    pub const fn i18n_key(self) -> &'static str {
        match self {
            Self::Cockpit => "tab_cockpit",
            Self::Models => "tab_models",
            Self::Storage => "tab_storage",
            Self::Tuning => "tab_tuning",
            Self::System => "tab_system",
            Self::Debug => "tab_debug",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "models" => Self::Models,
            "storage" => Self::Storage,
            "tuning" => Self::Tuning,
            "system" | "prefs" => Self::System,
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
    LegacyHelperFound,
    ModelsFound,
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
    pub battery: Metric<BatteryHealth>,
    pub history: TelemetryHistory,
    pub mem_pressure: String,
    pub ssd_avail_bytes: u64,
    pub ssd_total_bytes: u64,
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
            bar_show_ai: false,
            swap_alert_gb: 1.5,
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
    #[serde(default)]
    pub kv_calc_class: String,
    #[serde(default)]
    pub kv_calc_precision: String,
    pub storage: Option<StorageOverview>,
    pub app_leftover_plan: Option<AppLeftoverPlan>,
    pub launch_agents: Vec<LaunchAgentItem>,
    pub profiles: Vec<OptimizationProfile>,
    #[serde(default)]
    pub selected_profile_idx: Option<usize>,
    #[serde(default)]
    pub selected_bench_model: Option<String>,
    #[serde(default)]
    pub custom_prompt: String,
    #[serde(default)]
    pub bench_running: bool,
    pub bench_before: Option<BenchmarkResult>,
    pub bench_after: Option<BenchmarkResult>,
    pub ollama_tuning: Option<UiOllamaTuning>,
    pub pending_diff: Option<ConfigDiff>,
    pub journal: Vec<JournalEntry>,
    #[serde(default)]
    pub archived_journal_count: usize,
    pub cloud_savings: Option<CloudSavingsEstimate>,
    pub status_message: Option<String>,
    pub prefs: UiPrefsView,
}

impl UiRenderInput {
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
