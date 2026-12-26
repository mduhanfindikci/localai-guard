#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod i18n;
pub mod model;
pub mod render;

pub use i18n::{tr, Lang};
pub use model::{
    LoadState, OnboardingScenario, TabId, UiEngineItem, UiOllamaTuning, UiPortItem, UiPrefsView,
    UiProcItem, UiRenderInput, UiSnapshotSummary, UiThermalProfile, UiThermalSettings,
};
pub use render::{esc_html, fmt_bytes, fmt_temp_metric, render_app, render_onboarding};

#[cfg(test)]
mod tests {
    use super::*;
    use exis_core::{LegacyHelperAudit, MemoryBreakdown, Metric};
    use exis_providers::UnifiedModelInventory;

    fn sample_input(legacy_present: bool) -> UiRenderInput {
        UiRenderInput {
            lang: Lang::Tr,
            app_version: "2.5.1".into(),
            active_tab: TabId::Cockpit,
            show_onboarding: false,
            load_state: LoadState::Ready,
            snapshot: Some(UiSnapshotSummary {
                chip_name: "Apple M4".into(),
                memory: Metric::Value(MemoryBreakdown {
                    total_bytes: 16 * 1024 * 1024 * 1024,
                    used_bytes: 9 * 1024 * 1024 * 1024,
                    available_bytes: 7 * 1024 * 1024 * 1024,
                    used_pct: 56.3,
                    app_memory_bytes: 5 * 1024 * 1024 * 1024,
                    wired_bytes: 2 * 1024 * 1024 * 1024,
                    compressed_bytes: 2 * 1024 * 1024 * 1024,
                    cached_files_bytes: 4 * 1024 * 1024 * 1024,
                    swap_used_bytes: 0,
                    swap_total_bytes: 0,
                }),
                gpu_budget_bytes: Metric::Value(11 * 1024 * 1024 * 1024),
                gpu_utilization_pct: Metric::Value(12.0),
                cpu_temp_c: Metric::Value(44.2),
                gpu_temp_c: Metric::Value(41.8),
                mem_pressure: "Normal".into(),
                ssd_avail_bytes: 120 * 1024 * 1024 * 1024,
                ssd_total_bytes: 256 * 1024 * 1024 * 1024,
                fans: Vec::new(),
                sensors: Vec::new(),
                legacy_helper: LegacyHelperAudit {
                    present: legacy_present,
                    path: "/Library/Application Support/EXIS/exis-fan-helper".into(),
                    is_symlink: false,
                    is_regular_file: legacy_present,
                    is_setuid: legacy_present,
                    parent_dir_safe: true,
                    owner_uid: Some(0),
                    group_gid: Some(20),
                    mode_octal: Some("4750".into()),
                    can_restore_auto: legacy_present,
                    status_code: if legacy_present {
                        "legacy_setuid_4750".into()
                    } else {
                        "none".into()
                    },
                },
                engines: Vec::new(),
                loaded_models: Vec::new(),
                installed_ollama_models: vec!["llama3.1:8b".into()],
                top_procs: vec![UiProcItem {
                    name: "<script>alert(1)</script>".into(),
                    mem_bytes: 512 * 1024 * 1024,
                    can_close: false,
                }],
                cleanable_apps: Vec::new(),
                ports: Vec::new(),
                launch_at_login: false,
                debug_report: "OK".into(),
                updated_time_str: "03:30:00".into(),
            }),
            inventory: Some(UnifiedModelInventory {
                providers: Vec::new(),
                models: Vec::new(),
                total_disk_bytes: 0,
                unique_disk_bytes: 0,
                loaded_count: 0,
            }),
            selected_model_idx: None,
            fit_diagnosis: None,
            profiles: exis_core::builtin_optimization_profiles(),
            selected_profile_idx: Some(2),
            selected_bench_model: Some("llama3.1:8b".into()),
            bench_running: false,
            bench_before: None,
            bench_after: None,
            ollama_tuning: None,
            pending_diff: None,
            journal: Vec::new(),
            archived_journal_count: 0,
            cloud_savings: None,
            status_message: None,
            prefs: UiPrefsView::default(),
            thermal_settings: UiThermalSettings::default(),
        }
    }

    #[test]
    fn fixed_six_tabs_render_in_exact_manifesto_order_with_strict_csp() {
        let mut inp = sample_input(false);
        for tab in TabId::ALL {
            inp.active_tab = tab;
            let html = render_app(&inp);
            assert!(
                !html.contains("onclick=")
                    && !html.contains("onchange=")
                    && !html.contains("style="),
                "strict CSP violation in rendered tab {:?}",
                tab
            );
            assert!(
                !html.contains("<script>alert(1)</script>"),
                "XSS payload must be HTML-escaped"
            );
        }
        let html = render_app(&sample_input(false));
        let p0 = html.find(">Kokpit<").expect("Kokpit");
        let p1 = html.find(">Modeller<").expect("Modeller");
        let p2 = html.find(">AI Ayarları<").expect("AI Ayarları");
        let p3 = html.find(">Fan<").expect("Fan");
        let p4 = html.find(">Tercihler<").expect("Tercihler");
        let p5 = html.find(">Debug<").expect("Debug");
        assert!(p0 < p1 && p1 < p2 && p2 < p3 && p3 < p4 && p4 < p5);
    }

    #[test]
    fn onboarding_prioritizes_legacy_helper_security_alert_first() {
        let mut inp = sample_input(true);
        inp.show_onboarding = true;
        assert_eq!(
            inp.onboarding_scenario(),
            OnboardingScenario::LegacyHelperFound
        );
        let html = render_app(&inp);
        assert!(html.contains("Eski fan yardımcısı algılandı"));
        assert!(html.contains("open-remove-helper-modal"));
    }

    #[test]
    fn loading_and_error_states_render_cleanly_in_tr_and_en() {
        for lang in [Lang::Tr, Lang::En] {
            let mut loading = sample_input(false);
            loading.lang = lang;
            loading.load_state = LoadState::Loading;
            let h_load = render_app(&loading);
            assert!(h_load.contains("skeleton-line"));

            let mut err = sample_input(false);
            err.lang = lang;
            err.load_state = LoadState::Error("host_statistics64 failed".into());
            let h_err = render_app(&err);
            assert!(h_err.contains("host_statistics64 failed"));
            assert!(h_err.contains("data-action=\"refresh\""));
        }
    }

    #[test]
    fn fan_tab_renders_thermal_profiles_load_meter_and_sensors_with_strict_csp() {
        let mut inp = sample_input(false);
        inp.active_tab = TabId::Fan;
        if let Some(ref mut s) = inp.snapshot {
            s.fans.push(exis_core::FanReading {
                name: "Fan 0".into(),
                current_rpm: Metric::Value(2950),
                min_rpm: Metric::Value(1000),
                max_rpm: Metric::Value(4900),
            });
            s.sensors.push(exis_core::TempSensorReading {
                name: "CPU Core Average".into(),
                category: "CPU".into(),
                icon: "cpu".into(),
                temp_c: Metric::Value(54.5),
            });
        }
        let html = render_app(&inp);
        assert!(html.contains("meter-fill w-50"));
        assert!(html.contains("acc-group"));
        assert!(html.contains("set-thermal-guard-mode"));
        assert!(html.contains("select-thermal-profile"));
        assert!(html.contains("create-thermal-profile"));
        assert!(html.contains("CPU Core Average"));
        assert!(!html.contains("style=") && !html.contains("onclick="));
    }
}
