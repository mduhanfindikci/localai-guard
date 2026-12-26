use crate::i18n::{tr, Lang};
use crate::model::{LoadState, OnboardingScenario, TabId, UiRenderInput, UiSnapshotSummary};
use exis_bench::compare_benchmarks;
use exis_core::{FitStatus, Metric};
use exis_providers::ModelState;
use std::fmt::Write as _;

pub fn esc_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn fmt_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GB", b / GIB)
    } else if b >= MIB {
        format!("{:.0} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub fn fmt_temp_metric(m: &Metric<f64>, fahrenheit: bool, precise: bool, lang: Lang) -> String {
    match m {
        Metric::Value(c) if c.is_finite() => {
            let val = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { *c };
            let unit = if fahrenheit { "°F" } else { "°C" };
            if precise {
                format!("{val:.1} {unit}")
            } else {
                format!("{} {unit}", val.round() as i64)
            }
        }
        Metric::Unsupported => tr(lang, "metric_unsupported").to_string(),
        _ => tr(lang, "metric_unavailable").to_string(),
    }
}

pub fn fmt_metric_u32_rpm(m: &Metric<u32>, lang: Lang) -> String {
    match m {
        Metric::Value(v) => format!("{v} RPM"),
        Metric::Unsupported => tr(lang, "metric_unsupported").to_string(),
        Metric::Unavailable(_) => tr(lang, "metric_unavailable").to_string(),
    }
}

pub fn fmt_metric_f64(m: &Metric<f64>, suffix: &str, decimals: usize, lang: Lang) -> String {
    match m {
        Metric::Value(v) if v.is_finite() => format!("{v:.decimals$}{suffix}"),
        Metric::Unsupported => tr(lang, "metric_unsupported").to_string(),
        _ => tr(lang, "metric_unavailable").to_string(),
    }
}

pub fn fmt_metric_u64(m: &Metric<u64>, suffix: &str, lang: Lang) -> String {
    match m {
        Metric::Value(v) => format!("{v}{suffix}"),
        Metric::Unsupported => tr(lang, "metric_unsupported").to_string(),
        Metric::Unavailable(_) => tr(lang, "metric_unavailable").to_string(),
    }
}

/// Renders the entire Apple HIG semantic HTML+ARIA interface (strict CSP: zero inline `on*=` or `style=`).
pub fn render_app(input: &UiRenderInput) -> String {
    if input.show_onboarding {
        return render_onboarding(input);
    }

    let lang = input.lang;
    let mut out = String::with_capacity(8192);

    // Top Header + Fixed 6-tab segmented navigation
    let chip_pill = input
        .snapshot
        .as_ref()
        .map(|s| {
            let ram_gb = s
                .memory
                .value()
                .map(|m| ((m.total_bytes as f64) / 1_073_741_824.0).round() as u64)
                .unwrap_or(0);
            if ram_gb > 0 {
                format!("{} · {} GB", esc_html(&s.chip_name), ram_gb)
            } else {
                esc_html(&s.chip_name)
            }
        })
        .unwrap_or_else(|| "Apple Silicon".into());

    let _ = write!(
        out,
        "<header class=\"topbar\"><div class=\"brand\"><span class=\"brand-title\">EXIS</span><span class=\"chip-pill tabular\">{chip_pill}</span></div><nav class=\"tabs\" role=\"tablist\" aria-label=\"EXIS\">"
    );
    for (idx, tab) in TabId::ALL.iter().enumerate() {
        let active = *tab == input.active_tab;
        let cls = if active { "nav-btn active" } else { "nav-btn" };
        let sel = if active { "true" } else { "false" };
        let _ = write!(
            out,
            "<button type=\"button\" class=\"{cls}\" role=\"tab\" aria-selected=\"{sel}\" aria-controls=\"pane-{k}\" data-action=\"open-tab\" data-arg=\"{k}\" title=\"⌘{n}\">{lbl}</button>",
            k = tab.key(),
            n = idx + 1,
            lbl = esc_html(tr(lang, tab.i18n_key())),
        );
    }
    out.push_str("</nav></header>");

    // Global critical banner if legacy setuid 4750 helper exists
    if let Some(snap) = input.snapshot.as_ref() {
        if snap.legacy_helper.present {
            render_legacy_alert_banner(&mut out, snap, lang);
        }
    }

    // Status announcement region for VoiceOver
    if let Some(ref msg) = input.status_message {
        let _ = write!(
            out,
            "<div class=\"status-toast\" role=\"status\" aria-live=\"polite\">{}</div>",
            esc_html(msg)
        );
    }

    // Main tab panel
    let _ = write!(
        out,
        "<main class=\"content\"><section id=\"pane-{}\" class=\"pane\" role=\"tabpanel\">",
        input.active_tab.key()
    );
    match &input.load_state {
        LoadState::Loading => {
            let _ = write!(
                out,
                "<div class=\"state-card\" role=\"status\" aria-live=\"polite\"><div class=\"skeleton-line\"></div><p class=\"muted\">{}</p></div>",
                esc_html(tr(lang, "state_loading"))
            );
        }
        LoadState::Error(err) => {
            let _ = write!(
                out,
                "<div class=\"state-card state-error\" role=\"alert\"><h2>{}</h2><p class=\"muted\">{}</p><button type=\"button\" class=\"btn primary\" data-action=\"refresh\">{}</button></div>",
                esc_html(tr(lang, "state_error_title")),
                esc_html(err),
                esc_html(tr(lang, "btn_retry"))
            );
        }
        _ => match input.active_tab {
            TabId::Cockpit => render_cockpit(&mut out, input),
            TabId::Models => render_models(&mut out, input),
            TabId::Tuning => render_tuning(&mut out, input),
            TabId::Fan => render_fan(&mut out, input),
            TabId::Prefs => render_prefs(&mut out, input),
            TabId::Debug => render_debug(&mut out, input),
        },
    }
    out.push_str("</section></main>");

    // Footer bar
    let time_str = input
        .snapshot
        .as_ref()
        .map(|s| esc_html(&s.updated_time_str))
        .unwrap_or_default();
    let _ = write!(
        out,
        "<footer class=\"bottombar\"><div class=\"muted tabular\"><span class=\"live-dot\" aria-hidden=\"true\"></span>{} · {}s {time_str}</div><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"hide-window\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"open-tab\" data-arg=\"prefs\">{}</button></div></footer>",
        esc_html(tr(lang, "footer_live")),
        input.prefs.refresh_secs,
        esc_html(tr(lang, "btn_hide")),
        esc_html(tr(lang, "tab_prefs")),
    );

    out
}

/// 30-Second Read-Only Onboarding (0-3s scan -> 3-10s Hardware Mirror -> 10-20s Scenario A/B/C -> 20-30s CTA).
pub fn render_onboarding(input: &UiRenderInput) -> String {
    let lang = input.lang;
    let mut out = String::with_capacity(4096);

    let _ = write!(
        out,
        "<div class=\"onboarding\"><header class=\"ob-header\"><div><h1>{}</h1><p class=\"muted\">{}</p></div><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"toggle-lang\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"finish-onboarding\" data-arg=\"cockpit\">{}</button></div></header>",
        esc_html(tr(lang, "ob_title")),
        esc_html(tr(lang, "ob_subtitle")),
        if lang == Lang::Tr { "EN" } else { "TR" },
        esc_html(tr(lang, "ob_skip")),
    );

    match &input.load_state {
        LoadState::Loading => {
            let _ = write!(
                out,
                "<section class=\"card\" role=\"status\" aria-live=\"polite\"><div class=\"skeleton-line\"></div><p class=\"muted\">{}</p></section>",
                esc_html(tr(lang, "ob_scanning"))
            );
        }
        LoadState::Error(err) => {
            let _ = write!(
                out,
                "<section class=\"card state-error\" role=\"alert\"><h2>{}</h2><p class=\"muted\">{}</p><button type=\"button\" class=\"btn primary\" data-action=\"refresh\">{}</button></section>",
                esc_html(tr(lang, "state_error_title")),
                esc_html(err),
                esc_html(tr(lang, "btn_retry"))
            );
        }
        _ => {
            // Hardware Mirror (3-10s)
            if let Some(snap) = input.snapshot.as_ref() {
                let total_ram = snap
                    .memory
                    .value()
                    .map(|m| fmt_bytes(m.total_bytes))
                    .unwrap_or_else(|| tr(lang, "metric_unavailable").into());
                let free_ram = snap
                    .memory
                    .value()
                    .map(|m| fmt_bytes(m.available_bytes))
                    .unwrap_or_else(|| tr(lang, "metric_unavailable").into());
                let gpu_budget = snap
                    .gpu_budget_bytes
                    .copied_value()
                    .map(fmt_bytes)
                    .unwrap_or_else(|| tr(lang, "metric_unavailable").into());
                let class_hint =
                    hardware_class_hint(snap.gpu_budget_bytes.copied_value().unwrap_or(0), lang);

                let _ = write!(
                    out,
                    "<section class=\"card\"><div class=\"card-title\"><span>{}</span><span class=\"badge b-ok\">{}</span></div><div class=\"kpi-grid\"><div class=\"kpi\"><span class=\"muted\">{}</span><strong class=\"tabular\">{}</strong></div><div class=\"kpi\"><span class=\"muted\">{}</span><strong class=\"tabular\">{}</strong></div><div class=\"kpi\"><span class=\"muted\">{}</span><strong class=\"tabular\">{}</strong></div></div><p class=\"muted\">{}</p></section>",
                    esc_html(tr(lang, "ob_hw_mirror")),
                    esc_html(tr(lang, "ob_offline_badge")),
                    esc_html(&snap.chip_name),
                    esc_html(&total_ram),
                    esc_html(tr(lang, "ob_gpu_budget")),
                    esc_html(&gpu_budget),
                    esc_html(tr(lang, "ob_real_free")),
                    esc_html(&free_ram),
                    esc_html(&class_hint),
                );
            }

            // Single Most Valuable Finding (10-20s): Scenario A > B > C
            out.push_str("<section class=\"card\">");
            let _ = write!(
                out,
                "<div class=\"card-title\"><span>{}</span></div>",
                esc_html(tr(lang, "ob_finding_title"))
            );
            match input.onboarding_scenario() {
                OnboardingScenario::LegacyHelperFound => {
                    let path = input
                        .snapshot
                        .as_ref()
                        .map(|s| s.legacy_helper.path.as_str())
                        .unwrap_or("");
                    let _ = write!(
                        out,
                        "<div class=\"finding finding-crit\" role=\"alert\"><strong>{}</strong><p class=\"muted\"><code class=\"path\">{}</code></p><div class=\"row-actions\"><button type=\"button\" class=\"btn danger\" data-action=\"open-remove-helper-modal\">{}</button><button type=\"button\" class=\"btn\" data-action=\"restore-legacy-auto\">{}</button></div></div>",
                        esc_html(tr(lang, "ob_sec_alert")),
                        esc_html(path),
                        esc_html(tr(lang, "ob_sec_cta")),
                        esc_html(tr(lang, "btn_restore_auto")),
                    );
                }
                OnboardingScenario::ModelsFound => {
                    let (count, bytes) = input
                        .inventory
                        .as_ref()
                        .map(|inv| (inv.models.len(), inv.unique_disk_bytes))
                        .unwrap_or((0, 0));
                    let summary = if lang == Lang::Tr {
                        format!(
                            "Yerel sağlayıcılarda toplam {} kaplayan {} doğrulanmış model bulundu.",
                            fmt_bytes(bytes),
                            count
                        )
                    } else {
                        format!(
                            "Found {} verified local model(s) using {} net disk space.",
                            count,
                            fmt_bytes(bytes)
                        )
                    };
                    let _ = write!(
                        out,
                        "<div class=\"finding\"><p class=\"tabular\">{}</p><button type=\"button\" class=\"btn primary\" data-action=\"finish-onboarding\" data-arg=\"models\">{}</button></div>",
                        esc_html(&summary),
                        esc_html(tr(lang, "ob_models_cta")),
                    );
                }
                OnboardingScenario::CleanMac => {
                    let _ = write!(
                        out,
                        "<div class=\"finding\"><strong>{}</strong><p class=\"muted\">{}</p><button type=\"button\" class=\"btn primary\" data-action=\"finish-onboarding\" data-arg=\"cockpit\">{}</button></div>",
                        esc_html(tr(lang, "ob_clean_title")),
                        esc_html(tr(lang, "ob_clean_desc")),
                        esc_html(tr(lang, "ob_open_cockpit")),
                    );
                }
            }
            out.push_str("</section>");
        }
    }

    let _ = write!(
        out,
        "<div class=\"ob-footer\"><button type=\"button\" class=\"btn\" data-action=\"finish-onboarding\" data-arg=\"cockpit\">{}</button></div></div>",
        esc_html(tr(lang, "ob_open_cockpit")),
    );
    out
}

fn hardware_class_hint(gpu_budget_bytes: u64, lang: Lang) -> String {
    let gb = gpu_budget_bytes as f64 / 1_073_741_824.0;
    if gb >= 22.0 {
        if lang == Lang::Tr {
            "Önerilen sınıf: 14B (Q4) Rahat · 32B (Q4) Rahat/Zor".into()
        } else {
            "Recommended class: 14B (Q4) Comfortable · 32B (Q4) Comfortable/Tight".into()
        }
    } else if gb >= 10.0 {
        if lang == Lang::Tr {
            "Önerilen sınıf: 7B–8B (Q4) Rahat · 14B (Q4) Zor (q8_0 KV önerilir)".into()
        } else {
            "Recommended class: 7B–8B (Q4) Comfortable · 14B (Q4) Tight (q8_0 KV recommended)"
                .into()
        }
    } else if lang == Lang::Tr {
        "Önerilen sınıf: 3B–4B (Q4) Rahat · 7B–8B (Q4) Zor".into()
    } else {
        "Recommended class: 3B–4B (Q4) Comfortable · 7B–8B (Q4) Tight".into()
    }
}

fn render_legacy_alert_banner(out: &mut String, snap: &UiSnapshotSummary, lang: Lang) {
    let audit = &snap.legacy_helper;
    let mode = audit.mode_octal.as_deref().unwrap_or("?");
    let disabled = if audit.can_restore_auto {
        ""
    } else {
        " disabled"
    };
    let _ = write!(
        out,
        "<div class=\"banner banner-crit\" role=\"alert\"><div><strong>{}</strong><div class=\"muted tabular\"><code class=\"path\">{}</code> · mode {}</div></div><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"restore-legacy-auto\"{disabled}>{}</button><button type=\"button\" class=\"btn btn-sm danger\" data-action=\"open-remove-helper-modal\">{}</button></div></div>",
        esc_html(tr(lang, "legacy_title")),
        esc_html(&audit.path),
        esc_html(mode),
        esc_html(tr(lang, "btn_restore_auto")),
        esc_html(tr(lang, "btn_remove_helper")),
    );
}

fn render_cockpit(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;
    let Some(snap) = input.snapshot.as_ref() else {
        let _ = write!(
            out,
            "<div class=\"state-card\"><p class=\"muted\">{}</p><button type=\"button\" class=\"btn\" data-action=\"refresh\">{}</button></div>",
            esc_html(tr(lang, "state_loading")),
            esc_html(tr(lang, "btn_refresh"))
        );
        return;
    };

    // Top 4-card 3-Second Clarity Grid: 1. Memory -> 2. Loaded Model -> 3. Thermal -> 4. Savings
    out.push_str("<div class=\"grid-2\">");

    // 1. Unified Memory (single-source host_statistics64)
    let (ram_pct, ram_used_tot, ram_free, swap_str) = match &snap.memory {
        Metric::Value(m) => (
            format!("{:.1}%", m.used_pct),
            format!("{} / {}", fmt_bytes(m.used_bytes), fmt_bytes(m.total_bytes)),
            fmt_bytes(m.available_bytes),
            fmt_bytes(m.swap_used_bytes),
        ),
        _ => {
            let na = tr(lang, "metric_unavailable").to_string();
            (na.clone(), na.clone(), na.clone(), na)
        }
    };
    let gpu_budget = snap
        .gpu_budget_bytes
        .copied_value()
        .map(fmt_bytes)
        .unwrap_or_else(|| tr(lang, "metric_unavailable").into());
    let pressure_cls = match snap.mem_pressure.as_str() {
        "Kritik" | "Critical" => "badge b-crit",
        "Uyarı" | "Warning" => "badge b-warn",
        "Normal" => "badge b-ok",
        _ => "badge b-norm",
    };

    let _ = write!(
        out,
        "<article class=\"card\"><div class=\"card-title\"><span>{}</span><span class=\"{pressure_cls}\">{}</span></div><div class=\"kpi-hero tabular\">{}</div><div class=\"muted tabular\">{}</div><div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{} / {}</strong></div></article>",
        esc_html(tr(lang, "ck_memory")),
        esc_html(&snap.mem_pressure),
        esc_html(&ram_pct),
        esc_html(&ram_used_tot),
        esc_html(tr(lang, "ck_free")),
        esc_html(&ram_free),
        esc_html(tr(lang, "ck_swap")),
        esc_html(&swap_str),
        esc_html(tr(lang, "ob_gpu_budget")),
        esc_html(&gpu_budget),
        esc_html(tr(lang, "ck_ssd_free")),
        esc_html(&fmt_bytes(snap.ssd_avail_bytes)),
        esc_html(&fmt_bytes(snap.ssd_total_bytes)),
    );

    // 2. Running AI Models & Local Engines (clean layout, bottom action bar)
    let active_badge = if snap.loaded_models.is_empty() {
        format!(
            "<span class=\"badge b-norm\">{}</span>",
            if lang == Lang::Tr { "Boşta" } else { "Idle" }
        )
    } else {
        format!(
            "<span class=\"badge b-ok tabular\">{} {}</span>",
            snap.loaded_models.len(),
            if lang == Lang::Tr { "açık" } else { "active" }
        )
    };
    out.push_str("<article class=\"card card-flex\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span>{active_badge}</div><div class=\"card-body\">",
        esc_html(tr(lang, "ck_loaded_ai")),
    );
    if snap.loaded_models.is_empty() {
        let _ = write!(
            out,
            "<div class=\"muted\">{}</div>",
            esc_html(tr(lang, "ck_no_loaded"))
        );
    } else {
        for (name, sz) in &snap.loaded_models {
            let _ = write!(
                out,
                "<div class=\"kv-row\"><strong>{}</strong><span class=\"badge b-ok tabular\">{}</span></div>",
                esc_html(name),
                esc_html(&fmt_bytes(*sz))
            );
        }
    }
    if !snap.engines.is_empty() {
        out.push_str("<div class=\"sub-section mt-8\">");
        for eng in &snap.engines {
            let bcls = if eng.active {
                "badge b-ok"
            } else {
                "badge b-norm"
            };
            let _ = write!(
                out,
                "<div class=\"kv-row\"><span>{}</span><span class=\"{bcls}\">{}</span></div>",
                esc_html(&eng.name),
                esc_html(&eng.detail)
            );
        }
        out.push_str("</div>");
    } else if snap.loaded_models.is_empty() {
        let _ = write!(
            out,
            "<div class=\"muted mt-8\">{}</div>",
            esc_html(tr(lang, "ck_no_engines"))
        );
    }
    let _ = write!(
        out,
        "</div><div class=\"card-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"unload-ollama\"{}>{}</button><button type=\"button\" class=\"btn btn-sm primary\" data-action=\"open-clean-modal\">{}</button></div></article>",
        if snap.loaded_models.is_empty() { " disabled" } else { "" },
        esc_html(tr(lang, "btn_unload_ai")),
        esc_html(tr(lang, "btn_clean_mem")),
    );

    // 3. Temperature & Cooling (Read-Only)
    let cpu_t = fmt_temp_metric(
        &snap.cpu_temp_c,
        input.prefs.temp_unit_f,
        input.prefs.temp_precise,
        lang,
    );
    let gpu_t = fmt_temp_metric(
        &snap.gpu_temp_c,
        input.prefs.temp_unit_f,
        input.prefs.temp_precise,
        lang,
    );
    let fan_line = if let Some(f) = snap.fans.first() {
        format!(
            "{}: {}",
            esc_html(&f.name),
            esc_html(&fmt_metric_u32_rpm(&f.current_rpm, lang))
        )
    } else {
        esc_html(tr(lang, "fanless_badge"))
    };
    let _ = write!(
        out,
        "<article class=\"card\"><div class=\"card-title\"><span>{}</span><span class=\"badge b-norm\">{}</span></div><div class=\"kpi-hero tabular\">{}</div><div class=\"kv-row\"><span>GPU</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>Fan</span><strong class=\"tabular\">{fan_line}</strong></div></article>",
        esc_html(tr(lang, "ck_thermal")),
        esc_html(tr(lang, "badge_readonly")),
        esc_html(&cpu_t),
        esc_html(&gpu_t),
    );

    // 4. Optional Offline Cloud API Cost Savings Summary
    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><span class=\"badge b-norm\">{}</span></div>",
        esc_html(tr(lang, "ck_savings")),
        esc_html(tr(lang, "ob_offline_badge")),
    );
    if let Some(ref sav) = input.cloud_savings {
        let note = if lang == Lang::Tr {
            &sav.offline_disclaimer_tr
        } else {
            &sav.offline_disclaimer_en
        };
        let _ = write!(
            out,
            "<div class=\"kpi-hero tabular\">${:.2}</div><div class=\"muted tabular\">{} tokens</div><p class=\"muted\">{}</p>",
            sav.estimated_cloud_equivalent_usd,
            sav.total_local_tokens,
            esc_html(note),
        );
    } else {
        let _ = write!(
            out,
            "<div class=\"kpi-hero tabular\">$0.00</div><p class=\"muted\">{}</p>",
            if lang == Lang::Tr {
                "Yerel hız testi çalıştırdığınızda eşdeğer bulut maliyeti tamamen cihaz içinde hesaplanır."
            } else {
                "Run a local benchmark to estimate equivalent cloud API savings strictly on-device."
            }
        );
    }
    out.push_str("</article></div>");

    // Bottom 2-column detail: Top Apps + Temperature Sensors
    out.push_str("<div class=\"grid-2 mt-16\">");
    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span></div>",
        esc_html(tr(lang, "ck_top_apps"))
    );
    for (idx, p) in snap.top_procs.iter().take(8).enumerate() {
        let quit_btn = if p.can_close {
            format!(
                "<button type=\"button\" class=\"btn btn-sm\" data-action=\"quit-single-app\" data-arg=\"{}\">{}</button>",
                esc_html(&p.name),
                esc_html(tr(lang, "btn_quit_app"))
            )
        } else {
            String::new()
        };
        let _ = write!(
            out,
            "<div class=\"kv-row\"><span>{}. {}</span><div class=\"row-actions\"><strong class=\"tabular\">{}</strong>{quit_btn}</div></div>",
            idx + 1,
            esc_html(&p.name),
            esc_html(&fmt_bytes(p.mem_bytes)),
        );
    }
    out.push_str("</article>");

    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><button type=\"button\" class=\"btn btn-sm\" data-action=\"open-tab\" data-arg=\"fan\">{}</button></div>",
        esc_html(tr(lang, "ck_sensors")),
        if lang == Lang::Tr { "Tümünü Gör →" } else { "View All →" },
    );
    if snap.sensors.is_empty() {
        let _ = write!(
            out,
            "<p class=\"muted\">{}</p>",
            esc_html(tr(lang, "ck_no_sensors"))
        );
    } else {
        // Show concise key summary sensors in Cockpit (full categorized accordion lives in Fan tab)
        let key_sensors: Vec<_> = snap
            .sensors
            .iter()
            .filter(|s| {
                s.name == "CPU Core Average"
                    || s.name == "CPU Die Peak"
                    || s.name == "GPU Cluster Average"
                    || s.name == "Memory Proximity"
                    || s.name == "Power Manager Die Average"
                    || s.category == "Disk Sürücüleri"
            })
            .collect();
        let display_list: Vec<_> = if key_sensors.is_empty() {
            snap.sensors.iter().take(6).collect()
        } else {
            key_sensors
        };
        for sn in display_list {
            let val = fmt_temp_metric(
                &sn.temp_c,
                input.prefs.temp_unit_f,
                input.prefs.temp_precise,
                lang,
            );
            let _ = write!(
                out,
                "<div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div>",
                esc_html(&sn.name),
                esc_html(&val),
            );
        }
    }
    out.push_str("</article></div>");
}

fn render_models(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;
    out.push_str("<article class=\"card\">");
    let count_badge = input
        .inventory
        .as_ref()
        .map(|inv| {
            format!(
                "{} · {} net",
                inv.models.len(),
                fmt_bytes(inv.unique_disk_bytes)
            )
        })
        .unwrap_or_else(|| "--".into());
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><div class=\"row-actions\"><span class=\"badge b-norm tabular\">{}</span><button type=\"button\" class=\"btn btn-sm\" data-action=\"refresh-models\">{}</button></div></div>",
        esc_html(tr(lang, "md_inventory")),
        esc_html(&count_badge),
        esc_html(tr(lang, "btn_refresh")),
    );

    match input.inventory.as_ref() {
        None => {
            let _ = write!(
                out,
                "<p class=\"muted\">{}</p>",
                esc_html(tr(lang, "state_loading"))
            );
        }
        Some(inv) if inv.models.is_empty() => {
            let _ = write!(
                out,
                "<div class=\"empty-box\"><strong>{}</strong><p class=\"muted\">{}</p></div>",
                esc_html(tr(lang, "md_empty_title")),
                esc_html(tr(lang, "md_empty_step")),
            );
        }
        Some(inv) => {
            out.push_str("<div class=\"model-list\">");
            for (idx, m) in inv.models.iter().enumerate() {
                let st_badge = match m.state {
                    ModelState::Loaded => format!(
                        "<span class=\"badge b-ok\">{}</span>",
                        esc_html(tr(lang, "md_state_loaded"))
                    ),
                    ModelState::OnDisk => format!(
                        "<span class=\"badge b-norm\">{}</span>",
                        esc_html(tr(lang, "md_state_disk"))
                    ),
                };
                let quant = m
                    .quantization
                    .as_deref()
                    .map(|q| format!(" · {}", esc_html(q)))
                    .unwrap_or_default();
                let shared_txt = if m.shared_size_bytes > 0 {
                    format!(" · {} net", fmt_bytes(m.net_reclaimable_bytes))
                } else {
                    String::new()
                };
                let del_btns = if m.can_delete {
                    format!(
                        "<button type=\"button\" class=\"btn btn-sm\" data-action=\"plan-safe-delete\" data-arg=\"{idx}\">{}</button><button type=\"button\" class=\"btn btn-sm danger\" data-action=\"plan-clean-delete\" data-arg=\"{idx}\">{}</button>",
                        esc_html(tr(lang, "btn_safe_delete")),
                        esc_html(tr(lang, "btn_clean_delete")),
                    )
                } else {
                    String::new()
                };
                let _ = write!(
                    out,
                    "<div class=\"kv-row model-row\"><div><strong>{}</strong><div class=\"muted tabular\">{} · {}{}{}</div></div><div class=\"row-actions\">{st_badge}<button type=\"button\" class=\"btn btn-sm\" data-action=\"inspect-model\" data-arg=\"{idx}\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"diagnose-model\" data-arg=\"{idx}\">{}</button>{del_btns}</div></div>",
                    esc_html(&m.name),
                    esc_html(&m.provider_label),
                    esc_html(&fmt_bytes(m.total_size_bytes)),
                    esc_html(&shared_txt),
                    quant,
                    esc_html(tr(lang, "btn_path")),
                    esc_html(tr(lang, "btn_fit")),
                );
            }
            out.push_str("</div>");
        }
    }
    out.push_str("</article>");

    // Fit diagnosis panel (when selected)
    if let Some(ref fit) = input.fit_diagnosis {
        let (badge_cls, badge_lbl) = match fit.status {
            FitStatus::Comfortable => ("badge b-ok", tr(lang, "fit_comfortable")),
            FitStatus::Tight => ("badge b-warn", tr(lang, "fit_tight")),
            FitStatus::DoesNotFit => ("badge b-crit", tr(lang, "fit_does_not_fit")),
        };
        let reason = if lang == Lang::Tr {
            &fit.reason_tr
        } else {
            &fit.reason_en
        };
        let rec_html = fit
            .single_recommendation
            .as_ref()
            .map(|r| {
                let title = if lang == Lang::Tr {
                    &r.title_tr
                } else {
                    &r.title_en
                };
                format!(
                    "<div class=\"callout\"><strong>{}</strong> <span class=\"muted tabular\">(~{})</span></div>",
                    esc_html(title),
                    esc_html(&fmt_bytes(r.estimated_savings_bytes))
                )
            })
            .unwrap_or_default();
        let _ = write!(
            out,
            "<article class=\"card mt-16\"><div class=\"card-title\"><span>{}</span><span class=\"{badge_cls}\">{}</span></div><p>{}</p><div class=\"muted tabular\">Weights: {} · KV: {} · Overhead: {} · Total: {} / Budget: {}</div>{rec_html}</article>",
            esc_html(&fit.model_name),
            esc_html(badge_lbl),
            esc_html(reason),
            esc_html(&fmt_bytes(fit.weights_bytes)),
            esc_html(&fmt_bytes(fit.kv_cache_bytes)),
            esc_html(&fmt_bytes(fit.runtime_overhead_bytes)),
            esc_html(&fmt_bytes(fit.total_required_bytes)),
            esc_html(&fmt_bytes(fit.effective_budget_bytes)),
        );
    }

    // Path Inspector
    out.push_str("<article class=\"card mt-16\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span></div>",
        esc_html(tr(lang, "md_path_inspector"))
    );
    if let Some(m) = input
        .selected_model_idx
        .and_then(|i| input.inventory.as_ref().and_then(|inv| inv.models.get(i)))
    {
        let ppath = m.primary_path.as_deref().unwrap_or("");
        if !ppath.is_empty() {
            let _ = write!(
                out,
                "<div class=\"kv-row\"><strong>{}</strong><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"reveal-path\" data-arg=\"{}\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"copy-text\" data-arg=\"{}\">{}</button></div></div>",
                esc_html(&m.name),
                esc_html(ppath),
                esc_html(tr(lang, "btn_finder")),
                esc_html(ppath),
                esc_html(tr(lang, "btn_copy_path")),
            );
            if let Some(ref target) = m.symlink_target {
                let _ = write!(
                    out,
                    "<div><code class=\"path\">{} → {}</code></div>",
                    esc_html(ppath),
                    esc_html(target)
                );
            } else {
                let _ = write!(
                    out,
                    "<div><code class=\"path\">{}</code></div>",
                    esc_html(ppath)
                );
            }
        }
        for f in m.files.iter().take(8) {
            let disp = match &f.symlink_target {
                Some(t) if f.is_symlink => format!("{} → {}", f.path, t),
                _ => f.path.clone(),
            };
            let _ = write!(
                out,
                "<div class=\"muted tabular\"><code class=\"path\">{}</code> ({})</div>",
                esc_html(&disp),
                esc_html(&fmt_bytes(f.size_bytes))
            );
        }
    } else {
        let _ = write!(
            out,
            "<p class=\"muted\">{}</p>",
            esc_html(tr(lang, "md_path_hint"))
        );
    }
    out.push_str("</article>");
}

fn render_tuning(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;

    // 1. Speed & Low-Token Profiles (Shows currently matching live profile + instant diff & apply)
    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><span class=\"muted\">{}</span></div>",
        esc_html(tr(lang, "ai_profiles_title")),
        if lang == Lang::Tr {
            "Tek tıkla bellek/hız ayarı seç; her değişiklik SHA-256 yedekli ve geri alınabilir"
        } else {
            "One-click memory/speed profiles with SHA-256 backups and instant rollback"
        }
    );
    for (idx, p) in input.profiles.iter().enumerate() {
        let (name, summary) = if lang == Lang::Tr {
            (&p.name_tr, &p.summary_tr)
        } else {
            (&p.name_en, &p.summary_en)
        };
        let matches_live = input.ollama_tuning.as_ref().is_some_and(|t| {
            t.flash_attention == p.flash_attention
                && t.kv_cache_type == p.kv_cache_type.as_env_str()
                && t.keep_alive == p.keep_alive
                && t.max_loaded_models == p.max_loaded_models.to_string()
                && t.num_parallel == p.num_parallel.to_string()
        });
        let is_selected = input.selected_profile_idx == Some(idx);
        let row_cls = if is_selected {
            "kv-row profile-row selected"
        } else {
            "kv-row profile-row"
        };
        let live_badge = if matches_live {
            format!(
                "<span class=\"badge b-ok\">{}</span>",
                if lang == Lang::Tr { "Aktif" } else { "Active" }
            )
        } else {
            String::new()
        };
        let btn_html = if is_selected {
            format!(
                "<span class=\"badge b-norm\">{}</span>",
                esc_html(tr(lang, "badge_selected"))
            )
        } else {
            format!(
                "<button type=\"button\" class=\"btn btn-sm\" data-action=\"preview-profile\" data-arg=\"{idx}\">{}</button>",
                esc_html(tr(lang, "btn_select")),
            )
        };
        let _ = write!(
            out,
            "<div class=\"{row_cls}\"><div><strong>{}</strong><div class=\"muted\">{}</div><div class=\"muted tabular\">Bağlam: {} · KV: {} · Keep-Alive: {} · Yanıt sınırı: {} token</div></div><div class=\"row-actions\">{live_badge}{btn_html}</div></div>",
            esc_html(name),
            esc_html(summary),
            p.recommended_context,
            esc_html(p.kv_cache_type.as_env_str()),
            esc_html(&p.keep_alive),
            p.num_predict_cap,
        );
    }

    // Selected profile / manual diff & direct Apply button
    if let Some(ref diff) = input.pending_diff {
        out.push_str("<div class=\"callout mt-8\">");
        let _ = write!(
            out,
            "<strong>{}</strong>",
            if lang == Lang::Tr {
                "Uygulanacak Değişiklikler (Eski → Yeni):"
            } else {
                "Pending Changes (Old → New):"
            }
        );
        if diff.entries.is_empty() {
            let _ = write!(
                out,
                "<div class=\"muted mt-8\">{}</div>",
                if lang == Lang::Tr {
                    "Ollama zaten bu değerlerle çalışıyor; isterseniz Ollama'yı yeniden başlatarak doğrulayabilirsiniz."
                } else {
                    "Ollama already matches these values; you may still apply and restart."
                }
            );
        } else {
            for d in &diff.entries {
                let _ = write!(
                    out,
                    "<div class=\"tabular mt-8\"><code>{}</code>: {} → <strong>{}</strong></div>",
                    esc_html(&d.key),
                    esc_html(d.old_value.as_deref().unwrap_or("(yok)")),
                    esc_html(d.new_value.as_deref().unwrap_or("(sil)")),
                );
            }
        }
        let _ = write!(
            out,
            "<div class=\"row-actions mt-8\"><button type=\"button\" class=\"btn primary btn-sm\" data-action=\"apply-pending-diff\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"cancel-pending-diff\">{}</button></div></div>",
            esc_html(tr(lang, "btn_apply_now")),
            esc_html(tr(lang, "btn_cancel")),
        );
    }
    out.push_str("</article>");

    // 2. Interactive Manual Tuning with Scientific Explanations + Service Control
    out.push_str("<article class=\"card mt-16\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"ctrl-ollama\" data-arg=\"start\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"ctrl-ollama\" data-arg=\"restart\">{}</button><button type=\"button\" class=\"btn btn-sm danger\" data-action=\"ctrl-ollama\" data-arg=\"stop\">{}</button></div></div>",
        if lang == Lang::Tr {
            "2. İnce Ayarlar ve Bilimsel Etkileri (Ollama)"
        } else {
            "2. Manual Tuning & Scientific Impact (Ollama)"
        },
        if lang == Lang::Tr { "Başlat" } else { "Start" },
        if lang == Lang::Tr { "Yeniden Başlat" } else { "Restart" },
        if lang == Lang::Tr { "Durdur" } else { "Stop" },
    );
    if let Some(ref t) = input.ollama_tuning {
        let fa_chk = if t.flash_attention { " checked" } else { "" };
        let opt = |cur: &str, val: &str, lbl: &str| {
            let sel = if cur == val { " selected" } else { "" };
            format!("<option value=\"{val}\"{sel}>{}</option>", esc_html(lbl))
        };
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>Flash Attention</strong><div class=\"muted\">{}</div></div><input type=\"checkbox\" id=\"manualFlashAttn\"{fa_chk} aria-label=\"Flash Attention\" /></div>",
            if lang == Lang::Tr {
                "Dikkat matrisi bellek karmaşıklığını O(N²)'den O(N)'e indirir; uzun bağlamda (8K–16K) daha düşük RAM ve daha hızlı ilk yanıt (TTFT) sağlar."
            } else {
                "Reduces attention scratch memory from O(N²) to O(N), lowering RAM overhead and cutting TTFT on 8K–16K contexts."
            }
        );
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted\">{}</div></div><select id=\"manualKvCache\" class=\"input input-med\" aria-label=\"KV Cache\">{}{}{}</select></div>",
            if lang == Lang::Tr { "KV Önbellek Sıkıştırması" } else { "KV Cache Quantization" },
            if lang == Lang::Tr {
                "Formül: 2 × katman × bağlam × kv_head × head_dim × bayt × paralel. f16 (2 B) yerine q8_0 (~1,06 B) KV belleğini ~%47 azaltır; q4_0 (~0,56 B) ~%72 tasarruf verir."
            } else {
                "Formula: 2 × layers × ctx × kv_heads × head_dim × bytes × parallel. q8_0 saves ~47% KV memory vs f16 with negligible quality loss; q4_0 saves ~72%."
            },
            opt(&t.kv_cache_type, "f16", "f16 (2 B · Varsayılan)"),
            opt(&t.kv_cache_type, "q8_0", "q8_0 (1,06 B · Önerilen)"),
            opt(&t.kv_cache_type, "q4_0", "q4_0 (0,56 B · Maks. Tasarruf)"),
        );
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted\">{}</div></div><select id=\"manualKeepAlive\" class=\"input input-med\" aria-label=\"Keep Alive\">{}{}{}{}</select></div>",
            if lang == Lang::Tr { "Bellekte Sıcak Kalma (Keep-Alive)" } else { "Keep-Alive Duration" },
            if lang == Lang::Tr {
                "Son istekten sonra ağırlıkların RAM'de tutulma süresi. 0 hemen boşaltır (sonraki sohbette 1–4 sn yükleme); 15m ardışık kullanımda sıfır bekleme verir."
            } else {
                "How long weights stay resident in unified memory after a request. 0 frees RAM immediately (1–4s cold reload); 15m keeps interactive sessions instant."
            },
            opt(&t.keep_alive, "0", if lang == Lang::Tr { "0 (Hemen kapat)" } else { "0 (Unload now)" }),
            opt(&t.keep_alive, "5m", if lang == Lang::Tr { "5 dakika" } else { "5 minutes" }),
            opt(&t.keep_alive, "15m", if lang == Lang::Tr { "15 dakika" } else { "15 minutes" }),
            opt(&t.keep_alive, "30m", if lang == Lang::Tr { "30 dakika" } else { "30 minutes" }),
        );
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted\">{}</div></div><select id=\"manualMaxModels\" class=\"input input-med\" aria-label=\"Max Loaded Models\">{}{}{}</select></div>",
            if lang == Lang::Tr { "Aynı Anda Bellekteki Model Sayısı" } else { "Max Simultaneously Loaded Models" },
            if lang == Lang::Tr {
                "16 GB Mac'te 1 önerilir. 2+ model aynı anda RAM'de tutulursa Metal GPU çalışma kümesi (~10,7 GB) aşılır ve sistem SSD takasına (swap) düşerek hızı 5–10× düşürebilir."
            } else {
                "Keep at 1 on 16 GB Macs. Holding 2+ models concurrently can overflow Metal's GPU working set (~10.7 GB) and trigger 5–10× slower SSD swap."
            },
            opt(&t.max_loaded_models, "1", if lang == Lang::Tr { "1 model (Önerilen)" } else { "1 model (Recommended)" }),
            opt(&t.max_loaded_models, "2", if lang == Lang::Tr { "2 model (24 GB+)" } else { "2 models (24 GB+)" }),
            opt(&t.max_loaded_models, "3", if lang == Lang::Tr { "3 model (48 GB+)" } else { "3 models (48 GB+)" }),
        );
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted\">{}</div></div><select id=\"manualNumParallel\" class=\"input input-med\" aria-label=\"Parallel Requests\">{}{}{}</select></div>",
            if lang == Lang::Tr { "Eşzamanlı İstek Slotu (Paralellik)" } else { "Concurrent Request Slots (Parallelism)" },
            if lang == Lang::Tr {
                "Tek kullanıcıda mutlaka 1 olmalı. Her ek slot tüm KV önbelleğini bellekte çarpar (2 → 2× KV RAM, 4 → 4× KV RAM); tek kişi kullanırken hız artırmaz, yalnızca bellek tüketir."
            } else {
                "Keep at 1 for single-user Macs. Each extra slot multiplies KV cache allocation linearly (2 → 2× KV RAM, 4 → 4× KV RAM) with zero single-stream speedup."
            },
            opt(&t.num_parallel, "1", if lang == Lang::Tr { "1 (Tek kullanıcı · En az RAM)" } else { "1 (Single user · Lowest RAM)" }),
            opt(&t.num_parallel, "2", if lang == Lang::Tr { "2 (Çoklu istemci · 2× KV)" } else { "2 (Multi-client · 2× KV)" }),
            opt(&t.num_parallel, "4", if lang == Lang::Tr { "4 (Sunucu · 4× KV)" } else { "4 (Server · 4× KV)" }),
        );
        let _ = write!(
            out,
            "<div class=\"card-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"preview-manual-tuning\">{}</button><button type=\"button\" class=\"btn btn-sm primary\" data-action=\"apply-manual-tuning\">{}</button></div>",
            if lang == Lang::Tr { "Değişikliği Önizle" } else { "Preview Diff" },
            if lang == Lang::Tr { "Kaydet ve Ollama'yı Yeniden Başlat" } else { "Save & Restart Ollama" },
        );
    }
    out.push_str("</article>");

    // 3. Real Benchmark + 4. Active Change History & One-Click Rollback
    out.push_str("<div class=\"grid-2 mt-16\">");

    // Left: Real Guided Benchmark
    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span></div>",
        if lang == Lang::Tr {
            "3. Gerçek Hız Testi (Önce → Sonra)"
        } else {
            "3. Real Benchmark (Before → After)"
        },
    );

    let models = input
        .snapshot
        .as_ref()
        .map(|s| s.installed_ollama_models.as_slice())
        .unwrap_or(&[]);
    let chosen_model = input
        .selected_bench_model
        .as_deref()
        .filter(|m| !m.is_empty())
        .or_else(|| models.first().map(String::as_str))
        .unwrap_or("");

    if models.is_empty() {
        let _ = write!(
            out,
            "<p class=\"muted\">{}</p>",
            if lang == Lang::Tr {
                "Gerçek hız testi için bilgisayarda en az bir kurulu Ollama modeli olmalı (ör. ollama pull llama3.2:3b)."
            } else {
                "Install at least one Ollama model to run a real local benchmark (e.g. ollama pull llama3.2:3b)."
            }
        );
    } else {
        out.push_str("<div class=\"form-inline\">");
        out.push_str("<select id=\"benchModelSelect\" class=\"input\" data-select=\"bench-model\" aria-label=\"Benchmark Model\">");
        for m in models {
            let sel = if m == chosen_model { " selected" } else { "" };
            let _ = write!(
                out,
                "<option value=\"{}\"{sel}>{}</option>",
                esc_html(m),
                esc_html(m)
            );
        }
        out.push_str("</select>");
        let dis = if input.bench_running { " disabled" } else { "" };
        let run_lbl = if input.bench_running {
            if lang == Lang::Tr {
                "Ölçülüyor..."
            } else {
                "Benchmarking..."
            }
        } else if input.bench_before.is_none() {
            tr(lang, "btn_run_bench_before")
        } else {
            tr(lang, "btn_run_bench_after")
        };
        let _ = write!(
            out,
            "<button type=\"button\" class=\"btn primary btn-sm\" data-action=\"run-benchmark\"{dis}>{}</button>",
            esc_html(run_lbl)
        );
        if input.bench_before.is_some() || input.bench_after.is_some() {
            let _ = write!(
                out,
                "<button type=\"button\" class=\"btn btn-sm\" data-action=\"reset-benchmark\"{dis}>{}</button>",
                esc_html(tr(lang, "btn_reset_bench"))
            );
        }
        out.push_str("</div>");
    }

    match (&input.bench_before, &input.bench_after) {
        (None, None) => {
            let _ = write!(
                out,
                "<p class=\"muted mt-8\">{}</p>",
                if lang == Lang::Tr {
                    "Önce mevcut hızı ölç, sonra yukarıdan bir profil veya ince ayar uygulayıp aynı modelle tekrar ölç; gerçek tok/sn, ilk yanıt (TTFT) ve swap farkını gör."
                } else {
                    "Measure baseline first, apply a profile or tuning above, then re-measure the same model to compare real tok/s, TTFT, and swap."
                }
            );
        }
        (Some(before), None) => {
            let _ = write!(
                out,
                "<div class=\"callout mt-8\"><strong>{} ({})</strong><div class=\"kv-row\"><span>Üretim Hızı</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>İlk Yanıt (TTFT)</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>GPU Kullanımı</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>Sanal Bellek Artışı</span><strong class=\"tabular\">{}</strong></div><div class=\"kv-row\"><span>Isı Değişimi</span><strong class=\"tabular\">{}</strong></div></div>",
                if lang == Lang::Tr { "Önceki Ölçüm" } else { "Baseline (Before)" },
                esc_html(&before.model),
                esc_html(&fmt_metric_f64(&before.gen_tokens_per_sec, " tok/sn", 1, lang)),
                esc_html(&fmt_metric_u64(&before.ttft_ms, " ms", lang)),
                esc_html(&fmt_metric_f64(&before.gpu_offload_pct, "%", 0, lang)),
                esc_html(&fmt_bytes(before.swap_delta_bytes)),
                esc_html(&fmt_metric_f64(&before.thermal_delta_c, " °C", 1, lang)),
            );
        }
        (Some(before), Some(after)) => {
            let cmp = compare_benchmarks(before, after);
            let txt = if lang == Lang::Tr {
                &cmp.summary_tr
            } else {
                &cmp.summary_en
            };
            let _ = write!(
                out,
                "<div class=\"callout mt-8\"><strong>{}</strong><div class=\"kv-row\"><span>Üretim Hızı</span><strong class=\"tabular\">{} → {}</strong></div><div class=\"kv-row\"><span>İlk Yanıt (TTFT)</span><strong class=\"tabular\">{} → {}</strong></div><div class=\"kv-row\"><span>GPU Kullanımı</span><strong class=\"tabular\">{} → {}</strong></div><div class=\"kv-row\"><span>Sanal Bellek Artışı</span><strong class=\"tabular\">{} → {}</strong></div></div>",
                esc_html(txt),
                esc_html(&fmt_metric_f64(&before.gen_tokens_per_sec, " tok/sn", 1, lang)),
                esc_html(&fmt_metric_f64(&after.gen_tokens_per_sec, " tok/sn", 1, lang)),
                esc_html(&fmt_metric_u64(&before.ttft_ms, " ms", lang)),
                esc_html(&fmt_metric_u64(&after.ttft_ms, " ms", lang)),
                esc_html(&fmt_metric_f64(&before.gpu_offload_pct, "%", 0, lang)),
                esc_html(&fmt_metric_f64(&after.gpu_offload_pct, "%", 0, lang)),
                esc_html(&fmt_bytes(before.swap_delta_bytes)),
                esc_html(&fmt_bytes(after.swap_delta_bytes)),
            );
        }
        (None, Some(after)) => {
            let _ = write!(
                out,
                "<div class=\"callout mt-8\"><strong>{}</strong>: {}</div>",
                esc_html(&after.model),
                esc_html(&fmt_metric_f64(
                    &after.gen_tokens_per_sec,
                    " tok/sn",
                    1,
                    lang
                )),
            );
        }
    }
    out.push_str("</article>");

    // Right: Active Un-Reverted Transactions & One-Click Rollback (Reverted items disappear cleanly!)
    out.push_str("<article class=\"card card-flex\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><span class=\"badge {} tabular\">{}</span></div><div class=\"card-body\">",
        if lang == Lang::Tr {
            "4. Aktif Değişiklikler ve Geri Alma"
        } else {
            "4. Active Changes & One-Click Rollback"
        },
        if input.journal.is_empty() { "b-ok" } else { "b-warn" },
        if input.journal.is_empty() {
            if lang == Lang::Tr { "İlk Halinde".into() } else { "Original".into() }
        } else {
            format!("{} {}", input.journal.len(), if lang == Lang::Tr { "aktif" } else { "active" })
        },
    );
    if input.journal.is_empty() {
        let _ = write!(
            out,
            "<p class=\"muted\">{}</p>",
            if lang == Lang::Tr {
                "Tüm Ollama ayarları orijinal halinde — geri alınacak aktif değişiklik yok."
            } else {
                "All Ollama settings are at their original state — no active changes to undo."
            }
        );
    } else {
        for entry in input.journal.iter().rev().take(6) {
            let diff_summary: String = if entry.diff.is_empty() {
                entry.tx_id.clone()
            } else {
                entry
                    .diff
                    .iter()
                    .take(3)
                    .map(|d| {
                        format!(
                            "{}: {}→{}",
                            d.key.trim_start_matches("OLLAMA_"),
                            d.old_value.as_deref().unwrap_or("-"),
                            d.new_value.as_deref().unwrap_or("-")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            let _ = write!(
                out,
                "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted tabular\">{}</div></div><button type=\"button\" class=\"btn btn-sm\" data-action=\"restore-tx-point\" data-arg=\"{}\">{}</button></div>",
                esc_html(&entry.summary),
                esc_html(&diff_summary),
                esc_html(&entry.tx_id),
                if lang == Lang::Tr { "Geri Al" } else { "Revert" }
            );
        }
    }
    if input.archived_journal_count > 0 {
        let _ = write!(
            out,
            "<div class=\"kv-row mt-8\"><span class=\"muted tabular\">{} {}</span><button type=\"button\" class=\"btn btn-sm\" data-action=\"prune-tx-history\">{}</button></div>",
            input.archived_journal_count,
            if lang == Lang::Tr { "eski geri alınmış kayıt arşivde" } else { "reverted record(s) in archive" },
            if lang == Lang::Tr { "Arşivi Temizle" } else { "Clear Archive" }
        );
    }
    let _ = write!(
        out,
        "</div><div class=\"card-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"undo-last-tx\"{}>{}</button><button type=\"button\" class=\"btn btn-sm danger\" data-action=\"restore-all-tx\"{}>{}</button></div></article></div>",
        if input.journal.is_empty() { " disabled" } else { "" },
        esc_html(tr(lang, "btn_undo_last")),
        if input.journal.is_empty() { " disabled" } else { "" },
        esc_html(tr(lang, "btn_restore_all")),
    );
}

fn fan_load_bucket_class(
    cur: Option<u32>,
    min: Option<u32>,
    max: Option<u32>,
) -> (&'static str, u32) {
    let (Some(c), Some(lo), Some(hi)) = (cur, min, max) else {
        return ("w-0", 0);
    };
    if hi <= lo {
        return ("w-0", 0);
    }
    let pct = (((c.saturating_sub(lo) as f64) / ((hi - lo) as f64)) * 100.0).clamp(0.0, 100.0);
    let rounded = (pct.round() as u32).min(100);
    let bucket = match rounded {
        0..=4 => "w-0",
        5..=14 => "w-10",
        15..=24 => "w-20",
        25..=34 => "w-30",
        35..=44 => "w-40",
        45..=54 => "w-50",
        55..=64 => "w-60",
        65..=74 => "w-70",
        75..=84 => "w-80",
        85..=94 => "w-90",
        _ => "w-100",
    };
    (bucket, rounded)
}

fn display_sensor_category(cat: &str, lang: Lang) -> String {
    match (lang, cat) {
        (Lang::Tr, "CPU") => "İşlemci (CPU)".into(),
        (Lang::En, "CPU") => "Processor (CPU)".into(),
        (Lang::Tr, "GPU") => "Grafik (GPU)".into(),
        (Lang::En, "GPU") => "Graphics (GPU)".into(),
        (Lang::Tr, "Sistem") => "Sistem ve Güç".into(),
        (Lang::En, "Sistem") => "System & Power".into(),
        (Lang::Tr, "Disk Sürücüleri") => "Depolama (SSD)".into(),
        (Lang::En, "Disk Sürücüleri") => "Storage (SSD)".into(),
        _ => cat.to_string(),
    }
}

fn render_fan(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;
    let ts = &input.thermal_settings;

    // 1. Clean 2-column top row: Live Fan Status + Simple Thermal Alert Threshold
    out.push_str("<div class=\"grid-2\">");

    // Left: Live Fan Status
    out.push_str("<article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><span class=\"badge b-ok\">{}</span></div>",
        esc_html(tr(lang, "fan_live_title")),
        esc_html(tr(lang, "badge_readonly")),
    );
    if let Some(snap) = input.snapshot.as_ref() {
        if snap.fans.is_empty() {
            let _ = write!(
                out,
                "<div class=\"kv-row\"><strong>{}</strong><span class=\"badge b-norm\">{}</span></div>",
                esc_html(tr(lang, "fanless_badge")),
                esc_html(tr(lang, "metric_unsupported")),
            );
        } else {
            for f in &snap.fans {
                let (w_cls, pct) = fan_load_bucket_class(
                    f.current_rpm.copied_value(),
                    f.min_rpm.copied_value(),
                    f.max_rpm.copied_value(),
                );
                let _ = write!(
                    out,
                    "<div class=\"fan-item\"><div class=\"kv-row\"><strong>{}</strong><span class=\"tabular\">{} · {}%</span></div><div class=\"meter-track\" role=\"progressbar\" aria-valuenow=\"{pct}\" aria-valuemin=\"0\" aria-valuemax=\"100\"><div class=\"meter-fill {w_cls}\"></div></div><div class=\"muted tabular\">Min: {} · Max: {}</div></div>",
                    esc_html(&f.name),
                    esc_html(&fmt_metric_u32_rpm(&f.current_rpm, lang)),
                    pct,
                    esc_html(&fmt_metric_u32_rpm(&f.min_rpm, lang)),
                    esc_html(&fmt_metric_u32_rpm(&f.max_rpm, lang)),
                );
            }
        }
        let cpu_t = fmt_temp_metric(
            &snap.cpu_temp_c,
            input.prefs.temp_unit_f,
            input.prefs.temp_precise,
            lang,
        );
        let gpu_t = fmt_temp_metric(
            &snap.gpu_temp_c,
            input.prefs.temp_unit_f,
            input.prefs.temp_precise,
            lang,
        );
        let _ = write!(
            out,
            "<div class=\"kv-row mt-8\"><span>CPU / GPU</span><strong class=\"tabular\">{} · {}</strong></div>",
            esc_html(&cpu_t),
            esc_html(&gpu_t),
        );
    }
    out.push_str("</article>");

    // Right: Simplified Thermal Alert Threshold
    let guard_chk = if ts.thermal_guard_enabled {
        " checked"
    } else {
        ""
    };
    let tg_btn = |mode: &str, label_tr: &str, label_en: &str| {
        let active = ts.thermal_guard_mode == mode;
        let cls = if active {
            "btn btn-sm primary"
        } else {
            "btn btn-sm"
        };
        let lbl = if lang == Lang::Tr { label_tr } else { label_en };
        format!(
            "<button type=\"button\" class=\"{cls}\" data-action=\"set-thermal-guard-mode\" data-arg=\"{mode}\">{}</button>",
            esc_html(lbl)
        )
    };
    let _ = write!(
        out,
        "<article class=\"card\"><div class=\"card-title\"><span>{}</span></div><label class=\"kv-row\"><span>{}</span><input type=\"checkbox\" data-pref=\"thermal_guard_enabled\"{guard_chk} /></label><div class=\"kv-row\"><span>{}</span><div class=\"row-actions\">{}{}{}</div></div><p class=\"muted mt-8\">{}</p></article></div>",
        esc_html(tr(lang, "fan_guard_title")),
        if lang == Lang::Tr { "Yüksek sıcaklık uyarısı" } else { "High temperature alerts" },
        if lang == Lang::Tr { "Uyarı eşiği" } else { "Threshold" },
        tg_btn("balanced", "90 °C", "90 °C"),
        tg_btn("soft", "95 °C", "95 °C"),
        tg_btn("late", "98 °C", "98 °C"),
        esc_html(tr(lang, "fan_zero_root_note")),
    );

    // 2. Saved Thermal & Fan Monitoring Profiles (Create / Select / Delete — persisted to config.json; read-only hardware RPM)
    let live_cpu = input
        .snapshot
        .as_ref()
        .and_then(|s| s.cpu_temp_c.copied_value());
    out.push_str("<article class=\"card mt-16\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><span class=\"badge b-norm\">{}</span></div>",
        if lang == Lang::Tr {
            "Termal ve Fan İzleme Profilleri"
        } else {
            "Saved Thermal & Fan Monitoring Profiles"
        },
        if lang == Lang::Tr {
            "Donanım Yazma: Salt-Okunur (macOS Otomatik)"
        } else {
            "Hardware Write: Read-Only (macOS Automatic)"
        },
    );
    for p in &ts.profiles {
        let is_active = p.id == ts.active_profile_id;
        let label = match (lang, p.id.as_str()) {
            (Lang::Tr, "auto") => "Otomatik (macOS)".to_string(),
            (Lang::En, "auto") => "Automatic (macOS)".to_string(),
            (Lang::Tr, "quiet") => "Sessiz Hedef (1500 RPM)".to_string(),
            (Lang::En, "quiet") => "Quiet Target (1500 RPM)".to_string(),
            (Lang::Tr, "ai_cool") => "Dengeli AI Eğrisi (52–78 °C)".to_string(),
            (Lang::En, "ai_cool") => "Balanced AI Curve (52–78 °C)".to_string(),
            (Lang::Tr, "max") => "Yüksek Termal Tavan (Maks.)".to_string(),
            (Lang::En, "max") => "Performance Ceiling (Max)".to_string(),
            _ => p.name.clone(),
        };
        let spec = match p.mode.as_str() {
            "fixed" => format!("{} RPM hedef", p.fixed_rpm),
            "sensor" => format!(
                "{} · {:.0} °C → {:.0} °C",
                p.sensor_name, p.start_temp, p.max_temp
            ),
            _ => {
                if lang == Lang::Tr {
                    "macOS dinamik eğrisi".into()
                } else {
                    "macOS dynamic curve".into()
                }
            }
        };
        let live_note = match (p.mode.as_str(), live_cpu) {
            ("sensor", Some(t)) if t >= p.max_temp => {
                if lang == Lang::Tr {
                    " · Üst eşik aşıldı"
                } else {
                    " · Above ceiling"
                }
            }
            ("sensor", Some(t)) if t >= p.start_temp => {
                if lang == Lang::Tr {
                    " · Isınma aralığında"
                } else {
                    " · In ramp zone"
                }
            }
            ("sensor", Some(_)) => {
                if lang == Lang::Tr {
                    " · Serin aralıkta"
                } else {
                    " · Cool range"
                }
            }
            _ => "",
        };
        let action_html = if is_active {
            format!(
                "<span class=\"badge b-ok\">{}</span>",
                if lang == Lang::Tr { "Aktif" } else { "Active" }
            )
        } else {
            format!(
                "<button type=\"button\" class=\"btn btn-sm\" data-action=\"select-thermal-profile\" data-arg=\"{}\">{}</button>",
                esc_html(&p.id),
                esc_html(tr(lang, "btn_select"))
            )
        };
        let del_html = if !p.builtin {
            format!(
                "<button type=\"button\" class=\"btn btn-sm danger\" data-action=\"delete-thermal-profile\" data-arg=\"{}\">{}</button>",
                esc_html(&p.id),
                if lang == Lang::Tr { "Sil" } else { "Delete" }
            )
        } else {
            String::new()
        };
        let _ = write!(
            out,
            "<div class=\"kv-row\"><div><strong>{}</strong><div class=\"muted tabular\">{}{}</div></div><div class=\"row-actions\">{action_html}{del_html}</div></div>",
            esc_html(&label),
            esc_html(&spec),
            esc_html(live_note),
        );
    }
    let _ = write!(
        out,
        "<div class=\"callout mt-8\"><strong>{}</strong><div class=\"form-inline mt-8\"><input type=\"text\" id=\"newThermalProfileName\" class=\"input\" placeholder=\"{}\" /><select id=\"newThermalMode\" class=\"input input-med\" aria-label=\"Profile Mode\"><option value=\"sensor\">{}</option><option value=\"fixed\">{}</option></select><input type=\"number\" id=\"newThermalRpm\" class=\"input input-sm tabular\" value=\"2200\" min=\"1000\" max=\"4900\" step=\"100\" aria-label=\"Target RPM\" title=\"RPM\" /><input type=\"number\" id=\"newThermalStartTemp\" class=\"input input-sm tabular\" value=\"55\" min=\"35\" max=\"90\" aria-label=\"Start °C\" title=\"Başlangıç °C\" /><input type=\"number\" id=\"newThermalMaxTemp\" class=\"input input-sm tabular\" value=\"82\" min=\"45\" max=\"100\" aria-label=\"Max °C\" title=\"Üst °C\" /><button type=\"button\" class=\"btn btn-sm primary\" data-action=\"create-thermal-profile\">{}</button></div></div></article>",
        if lang == Lang::Tr { "Yeni Özel Profil Kaydet" } else { "Save New Custom Profile" },
        if lang == Lang::Tr { "Profil adı (örn. Gece AI)" } else { "Profile name (e.g. Night AI)" },
        if lang == Lang::Tr { "Sıcaklık Eğrisi (°C)" } else { "Temperature Curve (°C)" },
        if lang == Lang::Tr { "Sabit RPM Hedefi" } else { "Fixed RPM Target" },
        if lang == Lang::Tr { "Profili Kaydet" } else { "Save Profile" },
    );

    // 2. Categorized Live Temperature Sensors Accordion (downward-opening <details>)
    out.push_str("<article class=\"card mt-16\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span></div>",
        esc_html(tr(lang, "fan_sensors_title")),
    );
    if let Some(snap) = input.snapshot.as_ref() {
        if snap.sensors.is_empty() {
            let _ = write!(
                out,
                "<p class=\"muted\">{}</p>",
                esc_html(tr(lang, "ck_no_sensors"))
            );
        } else {
            let order = ["CPU", "GPU", "Sistem", "Disk Sürücüleri"];
            let mut rendered_any = false;
            for cat in order {
                let group: Vec<_> = snap.sensors.iter().filter(|s| s.category == cat).collect();
                if group.is_empty() {
                    continue;
                }
                rendered_any = true;
                // Compute summary average/peak for the accordion bar
                let vals: Vec<f64> = group
                    .iter()
                    .filter_map(|s| s.temp_c.copied_value())
                    .collect();
                let summary_metric = if vals.is_empty() {
                    Metric::Unavailable("".into())
                } else {
                    let avg = vals.iter().sum::<f64>() / vals.len() as f64;
                    Metric::Value((avg * 10.0).round() / 10.0)
                };
                let summary_temp = fmt_temp_metric(
                    &summary_metric,
                    input.prefs.temp_unit_f,
                    input.prefs.temp_precise,
                    lang,
                );
                let cat_label = display_sensor_category(cat, lang);
                let count_unit = if lang == Lang::Tr {
                    "sensör"
                } else {
                    "sensors"
                };
                let _ = write!(
                    out,
                    "<details class=\"acc-group\" data-acc=\"{}\"><summary class=\"acc-summary\"><span class=\"acc-title\">{}</span><span class=\"acc-meta tabular\">{} · {} {}</span></summary><div class=\"acc-body\">",
                    esc_html(cat),
                    esc_html(&cat_label),
                    esc_html(&summary_temp),
                    group.len(),
                    count_unit,
                );
                for sn in group {
                    let val = fmt_temp_metric(
                        &sn.temp_c,
                        input.prefs.temp_unit_f,
                        input.prefs.temp_precise,
                        lang,
                    );
                    let _ = write!(
                        out,
                        "<div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div>",
                        esc_html(&sn.name),
                        esc_html(&val),
                    );
                }
                out.push_str("</div></details>");
            }
            if !rendered_any {
                for sn in &snap.sensors {
                    let val = fmt_temp_metric(
                        &sn.temp_c,
                        input.prefs.temp_unit_f,
                        input.prefs.temp_precise,
                        lang,
                    );
                    let _ = write!(
                        out,
                        "<div class=\"kv-row\"><span>{}</span><strong class=\"tabular\">{}</strong></div>",
                        esc_html(&sn.name),
                        esc_html(&val),
                    );
                }
            }
        }
    }
    out.push_str("</article>");
}

fn render_prefs(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;
    let p = &input.prefs;
    let launch_checked = input.snapshot.as_ref().is_some_and(|s| s.launch_at_login);

    let chk = |b: bool| if b { " checked" } else { "" };

    let _ = write!(
        out,
        "<div class=\"grid-2\"><article class=\"card\"><div class=\"card-title\"><span>{}</span><span class=\"muted tabular\">v{}</span></div><label class=\"kv-row\"><span>{}</span><input type=\"checkbox\" data-pref=\"launch_at_login\"{} /></label><label class=\"kv-row\"><span>{}</span><input type=\"checkbox\" data-pref=\"show_dock_icon\"{} /></label><label class=\"kv-row\"><span>{}</span><input type=\"checkbox\" data-pref=\"hide_system_procs\"{} /></label><label class=\"kv-row\"><span>{}</span><input type=\"checkbox\" data-pref=\"temp_unit_f\"{} /></label><div class=\"row-actions mt-16\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"toggle-lang\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"toggle-theme\">{}</button><button type=\"button\" class=\"btn btn-sm\" data-action=\"show-onboarding\">{}</button></div></article>",
        esc_html(tr(lang, "prefs_general")),
        esc_html(&input.app_version),
        if lang == Lang::Tr { "Mac açıldığında EXIS'i başlat" } else { "Launch EXIS at login" },
        chk(launch_checked),
        if lang == Lang::Tr { "Dock simgesini göster" } else { "Show Dock icon" },
        chk(p.show_dock_icon),
        if lang == Lang::Tr { "Sistem süreçlerini gizle" } else { "Hide macOS system processes" },
        chk(p.hide_system_procs),
        if lang == Lang::Tr { "Fahrenheit (°F) kullan" } else { "Use Fahrenheit (°F)" },
        chk(p.temp_unit_f),
        if lang == Lang::Tr { "Dil: Türkçe → EN" } else { "Language: EN → Türkçe" },
        if lang == Lang::Tr { "Tema Değiştir" } else { "Switch Theme" },
        esc_html(tr(lang, "btn_show_onboarding")),
    );

    let _ = write!(
        out,
        "<article class=\"card\"><div class=\"card-title\"><span>{}</span></div><label class=\"kv-row\"><span>RAM %</span><input type=\"checkbox\" data-pref=\"bar_show_ram\"{} /></label><label class=\"kv-row\"><span>CPU °C</span><input type=\"checkbox\" data-pref=\"bar_show_temp\"{} /></label><label class=\"kv-row\"><span>Fan RPM</span><input type=\"checkbox\" data-pref=\"bar_show_fan\"{} /></label><label class=\"kv-row\"><span>AI</span><input type=\"checkbox\" data-pref=\"bar_show_ai\"{} /></label></article></div>",
        esc_html(tr(lang, "prefs_menubar")),
        chk(p.bar_show_ram),
        chk(p.bar_show_temp),
        chk(p.bar_show_fan),
        chk(p.bar_show_ai),
    );

    // Zero-Leftover EXIS Uninstaller card
    let _ = write!(
        out,
        "<article class=\"card mt-16\"><div class=\"card-title\"><span>{}</span><button type=\"button\" class=\"btn btn-sm danger\" data-action=\"open-uninstall-modal\">{}</button></div><p class=\"muted\">{}</p></article>",
        esc_html(tr(lang, "prefs_uninstall_title")),
        esc_html(tr(lang, "btn_open_uninstall")),
        esc_html(tr(lang, "prefs_uninstall_desc")),
    );
}

fn render_debug(out: &mut String, input: &UiRenderInput) {
    let lang = input.lang;
    let Some(snap) = input.snapshot.as_ref() else {
        let _ = write!(
            out,
            "<div class=\"state-card\"><p class=\"muted\">{}</p></div>",
            esc_html(tr(lang, "state_loading"))
        );
        return;
    };

    out.push_str("<div class=\"grid-2\"><article class=\"card\">");
    let _ = write!(
        out,
        "<div class=\"card-title\"><span>{}</span><button type=\"button\" class=\"btn btn-sm\" data-action=\"refresh\">{}</button></div>",
        esc_html(tr(lang, "dbg_ports")),
        esc_html(tr(lang, "btn_refresh")),
    );
    for port in &snap.ports {
        let bcls = if port.open {
            "badge b-ok tabular"
        } else {
            "badge b-norm"
        };
        let blbl = if port.open {
            format!("{}ms", port.latency_ms)
        } else if lang == Lang::Tr {
            "Kapalı".into()
        } else {
            "Closed".into()
        };
        let _ = write!(
            out,
            "<div class=\"kv-row\"><span><strong>{}</strong> <span class=\"muted tabular\">(:{})</span></span><span class=\"{bcls}\">{blbl}</span></div>",
            esc_html(&port.name),
            port.port,
        );
    }
    out.push_str("</article>");

    let _ = write!(
        out,
        "<article class=\"card\"><div class=\"card-title\"><span>{}</span><div class=\"row-actions\"><button type=\"button\" class=\"btn btn-sm\" data-action=\"open-activity-monitor\">{}</button><button type=\"button\" class=\"btn btn-sm primary\" data-action=\"copy-report\">{}</button></div></div><pre class=\"report-pre tabular\">{}</pre></article></div>",
        esc_html(tr(lang, "dbg_report")),
        esc_html(tr(lang, "btn_activity_monitor")),
        esc_html(tr(lang, "btn_copy_report")),
        esc_html(&snap.debug_report),
    );
}
