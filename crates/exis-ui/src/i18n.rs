use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    pub fn parse(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("en") {
            Self::En
        } else {
            Self::Tr
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::Tr => "tr",
            Self::En => "en",
        }
    }
}

/// Natural, idiomatic Turkish & English UI dictionary.
/// Zero UI strings are hardcoded in view templates.
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // Fixed 6-tab order: Kokpit, Modeller, AI Ayarları, Fan, Tercihler, Debug
        (Lang::Tr, "tab_cockpit") => "Kokpit",
        (Lang::En, "tab_cockpit") => "Cockpit",
        (Lang::Tr, "tab_models") => "Modeller",
        (Lang::En, "tab_models") => "Models",
        (Lang::Tr, "tab_tuning") => "AI Ayarları",
        (Lang::En, "tab_tuning") => "AI Settings",
        (Lang::Tr, "tab_fan") => "Fan",
        (Lang::En, "tab_fan") => "Fan",
        (Lang::Tr, "tab_prefs") => "Tercihler",
        (Lang::En, "tab_prefs") => "Preferences",
        (Lang::Tr, "tab_debug") => "Debug",
        (Lang::En, "tab_debug") => "Debug",

        // Common states
        (Lang::Tr, "state_loading") => "Sistem verileri okunuyor...",
        (Lang::En, "state_loading") => "Reading system telemetry...",
        (Lang::Tr, "state_error_title") => "Veri okunamadı",
        (Lang::En, "state_error_title") => "Unable to read data",
        (Lang::Tr, "btn_retry") => "Tekrar Dene",
        (Lang::En, "btn_retry") => "Retry",
        (Lang::Tr, "btn_refresh") => "Yenile",
        (Lang::En, "btn_refresh") => "Refresh",
        (Lang::Tr, "btn_cancel") => "İptal",
        (Lang::En, "btn_cancel") => "Cancel",
        (Lang::Tr, "metric_unavailable") => "Okunamıyor",
        (Lang::En, "metric_unavailable") => "Unavailable",
        (Lang::Tr, "metric_unsupported") => "Desteklenmiyor",
        (Lang::En, "metric_unsupported") => "Unsupported",

        // 30-Second Read-Only Onboarding
        (Lang::Tr, "ob_title") => "EXIS — Mac'in İçin Yerel AI ve Sistem Özeti",
        (Lang::En, "ob_title") => "EXIS — Local AI & System Cockpit for Apple Silicon",
        (Lang::Tr, "ob_subtitle") => "Yönetici izni gerektirmez · %100 çevrimdışı (yalnızca bu Mac)",
        (Lang::En, "ob_subtitle") => "Zero-root hardware scan · 100% offline (localhost only)",
        (Lang::Tr, "ob_scanning") => "RAM, GPU bütçesi, sıcaklık sensörleri ve yerel AI klasörleri kontrol ediliyor...",
        (Lang::En, "ob_scanning") => "Scanning memory, Metal GPU budget, sensors, and local AI folders...",
        (Lang::Tr, "ob_hw_mirror") => "Donanım Özeti",
        (Lang::En, "ob_hw_mirror") => "Hardware Mirror",
        (Lang::Tr, "ob_gpu_budget") => "GPU AI Bütçesi (Metal)",
        (Lang::En, "ob_gpu_budget") => "GPU AI Budget (Metal)",
        (Lang::Tr, "ob_real_free") => "Gerçek Boş RAM",
        (Lang::En, "ob_real_free") => "Real Free Memory",
        (Lang::Tr, "ob_offline_badge") => "%100 Çevrimdışı",
        (Lang::En, "ob_offline_badge") => "100% Offline",
        (Lang::Tr, "ob_finding_title") => "Öne Çıkan Bulgu",
        (Lang::En, "ob_finding_title") => "Primary Finding",
        (Lang::Tr, "ob_sec_alert") => "Eski fan yardımcısı algılandı",
        (Lang::En, "ob_sec_alert") => "Legacy setuid fan helper detected",
        (Lang::Tr, "ob_sec_cta") => "Güvenle Kaldır...",
        (Lang::En, "ob_sec_cta") => "Safely Remove...",
        (Lang::Tr, "ob_models_cta") => "Modelleri ve RAM Uyumunu Gör",
        (Lang::En, "ob_models_cta") => "View Models & Memory Fit",
        (Lang::Tr, "ob_clean_title") => "Bilgisayarında henüz yerel AI modeli yok",
        (Lang::En, "ob_clean_title") => "No local AI models detected yet",
        (Lang::Tr, "ob_clean_desc") => "Mac'inin GPU bütçesiyle 7B–8B (Q4) modellerle rahatça başlayabilirsin.",
        (Lang::En, "ob_clean_desc") => "Your Mac's Metal GPU budget is ready for 7B–8B (Q4) models.",
        (Lang::Tr, "ob_open_cockpit") => "Kokpit'e Geç",
        (Lang::En, "ob_open_cockpit") => "Open Cockpit",
        (Lang::Tr, "ob_skip") => "Geç",
        (Lang::En, "ob_skip") => "Skip",

        // Cockpit (3-Second Clarity)
        (Lang::Tr, "ck_memory") => "Bellek (RAM)",
        (Lang::En, "ck_memory") => "Unified Memory (RAM)",
        (Lang::Tr, "ck_loaded_ai") => "Çalışan AI Modelleri",
        (Lang::En, "ck_loaded_ai") => "Running AI Models",
        (Lang::Tr, "ck_thermal") => "Sıcaklık ve Fan",
        (Lang::En, "ck_thermal") => "Temperature & Fan",
        (Lang::Tr, "ck_savings") => "Tahmini Bulut Tasarrufu",
        (Lang::En, "ck_savings") => "Estimated Cloud Savings",
        (Lang::Tr, "ck_free") => "Boş Bellek",
        (Lang::En, "ck_free") => "Free Memory",
        (Lang::Tr, "ck_swap") => "Sanal Bellek (Swap)",
        (Lang::En, "ck_swap") => "Swap Used",
        (Lang::Tr, "ck_ssd_free") => "Boş Disk Alanı",
        (Lang::En, "ck_ssd_free") => "SSD Free",
        (Lang::Tr, "ck_top_apps") => "En Çok RAM Kullanan Uygulamalar",
        (Lang::En, "ck_top_apps") => "Top Memory Consumers",
        (Lang::Tr, "ck_sensors") => "Özet Sıcaklık Sensörleri",
        (Lang::En, "ck_sensors") => "Key Temperature Sensors",
        (Lang::Tr, "ck_no_loaded") => "Şu an RAM'de açık AI modeli yok.",
        (Lang::En, "ck_no_loaded") => "No AI models are currently loaded in memory.",
        (Lang::Tr, "ck_no_engines") => "Çalışan yerel AI motoru yok (Ollama, LM Studio, MLX).",
        (Lang::En, "ck_no_engines") => "No active local AI engine running (Ollama, LM Studio, MLX).",
        (Lang::Tr, "ck_no_sensors") => "Okunabilir sıcaklık sensörü bulunamadı.",
        (Lang::En, "ck_no_sensors") => "No readable temperature sensors detected.",
        (Lang::Tr, "btn_unload_ai") => "Yüklü Modelleri Kapat",
        (Lang::En, "btn_unload_ai") => "Unload Running Models",
        (Lang::Tr, "btn_clean_mem") => "RAM Temizle...",
        (Lang::En, "btn_clean_mem") => "Clean Memory...",
        (Lang::Tr, "btn_quit_app") => "Kapat",
        (Lang::En, "btn_quit_app") => "Quit",

        // Models tab
        (Lang::Tr, "md_inventory") => "Bilgisayarındaki AI Modelleri",
        (Lang::En, "md_inventory") => "Installed Local AI Models",
        (Lang::Tr, "md_empty_title") => "Kurulu yerel AI modeli bulunamadı",
        (Lang::En, "md_empty_title") => "No verified local AI models found",
        (Lang::Tr, "md_empty_step") => "Ollama, LM Studio, Hugging Face/MLX veya ~/Models klasörüne bir model indirdikten sonra Yenile'ye bas.",
        (Lang::En, "md_empty_step") => "Install a model in Ollama, LM Studio, Hugging Face/MLX, or ~/Models, then click Refresh.",
        (Lang::Tr, "md_state_loaded") => "RAM'de Açık",
        (Lang::En, "md_state_loaded") => "Loaded",
        (Lang::Tr, "md_state_disk") => "Diskte",
        (Lang::En, "md_state_disk") => "On Disk",
        (Lang::Tr, "md_path_inspector") => "Dosya Konumu",
        (Lang::En, "md_path_inspector") => "File Path Inspector",
        (Lang::Tr, "md_path_hint") => "Gerçek disk yolunu görmek için bir modelde \"Konum\" düğmesine bas.",
        (Lang::En, "md_path_hint") => "Select \"Path\" on any model to inspect real disk paths and symlink targets.",
        (Lang::Tr, "btn_path") => "Konum",
        (Lang::En, "btn_path") => "Path",
        (Lang::Tr, "btn_fit") => "RAM Uyumu",
        (Lang::En, "btn_fit") => "Memory Fit",
        (Lang::Tr, "btn_finder") => "Finder'da Göster",
        (Lang::En, "btn_finder") => "Reveal in Finder",
        (Lang::Tr, "btn_copy_path") => "Yolu Kopyala",
        (Lang::En, "btn_copy_path") => "Copy Path",
        (Lang::Tr, "btn_safe_delete") => "Çöp Kutusuna Taşı",
        (Lang::En, "btn_safe_delete") => "Move to Trash",
        (Lang::Tr, "btn_clean_delete") => "Kalıcı Sil",
        (Lang::En, "btn_clean_delete") => "Clean Delete",
        (Lang::Tr, "fit_comfortable") => "Rahat Çalışır",
        (Lang::En, "fit_comfortable") => "Comfortable",
        (Lang::Tr, "fit_tight") => "Sınırda (Zorlanabilir)",
        (Lang::En, "fit_tight") => "Tight",
        (Lang::Tr, "fit_does_not_fit") => "RAM'e Sığmaz",
        (Lang::En, "fit_does_not_fit") => "Does Not Fit",

        // AI Settings / Benchmark / Optimizer / Transactions
        (Lang::Tr, "ai_profiles_title") => "1. Hız ve Az Token Profili Seç",
        (Lang::En, "ai_profiles_title") => "1. Choose Speed & Low-Token Profile",
        (Lang::Tr, "ai_ollama_title") => "Aktif Ollama Ayarları",
        (Lang::En, "ai_ollama_title") => "Active Ollama Settings",
        (Lang::Tr, "ai_bench_title") => "2. Gerçek Hız Testi (Önce Ölç → Profili Uygula → Tekrar Ölç)",
        (Lang::En, "ai_bench_title") => "2. Real Benchmark (Measure Before → Apply Profile → Measure After)",
        (Lang::Tr, "ai_journal_title") => "3. Değişiklik Geçmişi ve Tek Tıkla Geri Alma",
        (Lang::En, "ai_journal_title") => "3. Change History & One-Click Rollback",
        (Lang::Tr, "ai_journal_empty") => "EXIS henüz hiçbir Ollama ayarını değiştirmedi.",
        (Lang::En, "ai_journal_empty") => "EXIS has not modified any Ollama settings yet.",
        (Lang::Tr, "btn_apply_now") => "Bu Profili Uygula ve Ollama'yı Yeniden Başlat",
        (Lang::En, "btn_apply_now") => "Apply This Profile & Restart Ollama",
        (Lang::Tr, "btn_undo_last") => "Son İşlemi Geri Al",
        (Lang::En, "btn_undo_last") => "Undo Last Change",
        (Lang::Tr, "btn_restore_all") => "Tümünü İlk Haline Döndür",
        (Lang::En, "btn_restore_all") => "Restore All to Original",
        (Lang::Tr, "btn_run_bench_before") => "1. Mevcut Hızı Ölç (Önce)",
        (Lang::En, "btn_run_bench_before") => "1. Measure Baseline (Before)",
        (Lang::Tr, "btn_run_bench_after") => "2. Tekrar Ölç ve Kıyasla (Sonra)",
        (Lang::En, "btn_run_bench_after") => "2. Re-Measure & Compare (After)",
        (Lang::Tr, "btn_reset_bench") => "Testi Sıfırla",
        (Lang::En, "btn_reset_bench") => "Reset",
        (Lang::Tr, "btn_select") => "Seç",
        (Lang::En, "btn_select") => "Select",
        (Lang::Tr, "badge_selected") => "Seçili",
        (Lang::En, "badge_selected") => "Selected",

        // Fan & Thermal (Clean, Simplified, Accordion Sensors)
        (Lang::Tr, "fan_live_title") => "Canlı Fan Durumu",
        (Lang::En, "fan_live_title") => "Live Fan Status",
        (Lang::Tr, "fan_guard_title") => "Termal Uyarı Eşiği",
        (Lang::En, "fan_guard_title") => "Thermal Alert Threshold",
        (Lang::Tr, "fan_sensors_title") => "Canlı Sıcaklık Sensörleri (Kategorilere Göre)",
        (Lang::En, "fan_sensors_title") => "Live Temperature Sensors (By Category)",
        (Lang::Tr, "fan_zero_root_note") => "macOS fiziksel fan hızını otomatik yönetir; EXIS yönetici izni istemeden fan devrini ve tüm sensörleri canlı takip eder.",
        (Lang::En, "fan_zero_root_note") => "macOS manages physical fan speed automatically; EXIS monitors live RPM and sensors with zero root privileges.",
        (Lang::Tr, "badge_readonly") => "Canlı İzleme",
        (Lang::En, "badge_readonly") => "Live Monitor",
        (Lang::Tr, "fanless_badge") => "Pasif Soğutma (Fansız Mac)",
        (Lang::En, "fanless_badge") => "Passive Cooling (Fanless Mac)",
        (Lang::Tr, "legacy_title") => "Güvenlik Uyarısı: Eski Fan Yardımcısı Bulundu",
        (Lang::En, "legacy_title") => "Security Alert: Legacy Setuid Fan Helper Detected",
        (Lang::Tr, "btn_restore_auto") => "Otomatiğe Döndür",
        (Lang::En, "btn_restore_auto") => "Restore Automatic",
        (Lang::Tr, "btn_remove_helper") => "Eski Yardımcıyı Kaldır...",
        (Lang::En, "btn_remove_helper") => "Remove Legacy Helper...",

        // Preferences & Zero-Leftover Uninstaller
        (Lang::Tr, "prefs_general") => "Genel Ayarlar",
        (Lang::En, "prefs_general") => "General Preferences",
        (Lang::Tr, "prefs_menubar") => "Menü Çubuğunda Göster",
        (Lang::En, "prefs_menubar") => "Menu Bar Display",
        (Lang::Tr, "prefs_uninstall_title") => "EXIS'i Tamamen Kaldır (Sıfır Artık)",
        (Lang::En, "prefs_uninstall_title") => "Completely Uninstall EXIS (Zero Leftovers)",
        (Lang::Tr, "prefs_uninstall_desc") => "EXIS'in değiştirdiği AI ayarlarını ilk haline döndürür, kendi AI modellerine dokunmadan yalnızca EXIS dosyalarını temizler.",
        (Lang::En, "prefs_uninstall_desc") => "Optionally restores EXIS AI settings to original backups and removes only EXIS-owned files while keeping your AI models untouched.",
        (Lang::Tr, "btn_open_uninstall") => "Kaldırma Listesini Gör...",
        (Lang::En, "btn_open_uninstall") => "Preview Removal List...",
        (Lang::Tr, "btn_show_onboarding") => "Donanım Özetini Tekrar Göster",
        (Lang::En, "btn_show_onboarding") => "Show Hardware Mirror Again",

        // Debug
        (Lang::Tr, "dbg_ports") => "Yerel AI Servis Portları (127.0.0.1)",
        (Lang::En, "dbg_ports") => "Local AI Service Ports (127.0.0.1)",
        (Lang::Tr, "dbg_report") => "Sistem ve AI Teşhis Raporu",
        (Lang::En, "dbg_report") => "System & Local AI Diagnostic Report",
        (Lang::Tr, "btn_activity_monitor") => "Etkinlik Monitörü'nü Aç",
        (Lang::En, "btn_activity_monitor") => "Open Activity Monitor",
        (Lang::Tr, "btn_copy_report") => "Raporu Kopyala",
        (Lang::En, "btn_copy_report") => "Copy Report",

        // Footer
        (Lang::Tr, "footer_live") => "Canlı · %100 Çevrimdışı",
        (Lang::En, "footer_live") => "Live · 100% Offline",
        (Lang::Tr, "btn_hide") => "Pencereyi Gizle",
        (Lang::En, "btn_hide") => "Hide Window",

        _ => "",
    }
}
