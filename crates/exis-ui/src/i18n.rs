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

/// Natural macOS-grade Turkish & English dictionary for the 6-tab Zero-Root Suite.
/// Every term matches Apple System Settings / Activity Monitor clarity without raw jargon.
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // 6 logical tabs: Genel Bakış, Modeller, Temizlik, Yapay Zeka, Sistem, Tanı
        (Lang::Tr, "tab_cockpit") => "Genel Bakış",
        (Lang::En, "tab_cockpit") => "Overview",
        (Lang::Tr, "tab_models") => "Modeller",
        (Lang::En, "tab_models") => "Models",
        (Lang::Tr, "tab_storage") => "Temizlik",
        (Lang::En, "tab_storage") => "Cleanup",
        (Lang::Tr, "tab_tuning") => "Yapay Zeka",
        (Lang::En, "tab_tuning") => "AI Tuning",
        (Lang::Tr, "tab_system") => "Sistem",
        (Lang::En, "tab_system") => "System",
        (Lang::Tr, "tab_debug") => "Tanı",
        (Lang::En, "tab_debug") => "Diagnostics",

        // Common states & buttons
        (Lang::Tr, "state_loading") => "Sistem bilgileri okunuyor...",
        (Lang::En, "state_loading") => "Reading system information...",
        (Lang::Tr, "state_error_title") => "Bilgiler okunamadı",
        (Lang::En, "state_error_title") => "Unable to read data",
        (Lang::Tr, "btn_retry") => "Tekrar Dene",
        (Lang::En, "btn_retry") => "Retry",
        (Lang::Tr, "btn_refresh") => "Yenile",
        (Lang::En, "btn_refresh") => "Refresh",
        (Lang::Tr, "btn_cancel") => "Vazgeç",
        (Lang::En, "btn_cancel") => "Cancel",
        (Lang::Tr, "metric_unavailable") => "Okunamıyor",
        (Lang::En, "metric_unavailable") => "Unavailable",
        (Lang::Tr, "metric_unsupported") => "Desteklenmiyor",
        (Lang::En, "metric_unsupported") => "Unsupported",

        // 30-Second Read-Only Onboarding
        (Lang::Tr, "ob_title") => "EXIS — Mac'in İçin Sistem, Temizlik ve Yerel Yapay Zeka",
        (Lang::En, "ob_title") => "EXIS — System, Cleanup & Local AI for Apple Silicon",
        (Lang::Tr, "ob_subtitle") => "Yönetici şifresi istemez · %100 çevrimdışı (yalnızca bu Mac)",
        (Lang::En, "ob_subtitle") => "Zero-root · 100% offline (this Mac only)",
        (Lang::Tr, "ob_scanning") => "Bellek, grafik bütçesi, sensörler ve yerel model klasörleri inceleniyor...",
        (Lang::En, "ob_scanning") => "Scanning memory, Metal GPU budget, sensors, and local AI folders...",
        (Lang::Tr, "ob_hw_mirror") => "Donanım Özeti",
        (Lang::En, "ob_hw_mirror") => "Hardware Summary",
        (Lang::Tr, "ob_gpu_budget") => "Grafik Bellek Bütçesi",
        (Lang::En, "ob_gpu_budget") => "Metal GPU Budget",
        (Lang::Tr, "ob_real_free") => "Kullanılabilir Bellek",
        (Lang::En, "ob_real_free") => "Available Memory",
        (Lang::Tr, "ob_offline_badge") => "Çevrimdışı",
        (Lang::En, "ob_offline_badge") => "Offline",
        (Lang::Tr, "ob_finding_title") => "İlk Tespit",
        (Lang::En, "ob_finding_title") => "Primary Finding",
        (Lang::Tr, "ob_sec_alert") => "Eski fan yardımcısı tespit edildi",
        (Lang::En, "ob_sec_alert") => "Legacy setuid fan helper detected",
        (Lang::Tr, "ob_sec_cta") => "Güvenle Kaldır...",
        (Lang::En, "ob_sec_cta") => "Safely Remove...",
        (Lang::Tr, "ob_models_cta") => "Modelleri İncele",
        (Lang::En, "ob_models_cta") => "Inspect Models",
        (Lang::Tr, "ob_clean_title") => "Henüz kurulu yerel model bulunamadı",
        (Lang::En, "ob_clean_title") => "No local AI models detected yet",
        (Lang::Tr, "ob_clean_desc") => "Mac'in 7B–8B yerel modeller için hazır. İstersen doğrudan Genel Bakış'a veya Temizlik sekmesine geçebilirsin.",
        (Lang::En, "ob_clean_desc") => "Your Mac is ready for 7B–8B local models, or jump straight to Overview and Cleanup.",
        (Lang::Tr, "ob_open_cockpit") => "Genel Bakış'a Geç",
        (Lang::En, "ob_open_cockpit") => "Open Overview",
        (Lang::Tr, "ob_skip") => "Geç",
        (Lang::En, "ob_skip") => "Skip",

        // Tab 1: Overview (Genel Bakış)
        (Lang::Tr, "ck_memory") => "Bellek (RAM)",
        (Lang::En, "ck_memory") => "Memory (RAM)",
        (Lang::Tr, "ck_loaded_ai") => "Açık Modeller",
        (Lang::En, "ck_loaded_ai") => "Running AI Models",
        (Lang::Tr, "ck_hw_health") => "Donanım Sağlığı",
        (Lang::En, "ck_hw_health") => "Hardware Health",
        (Lang::Tr, "ck_storage_savings") => "Depolama Özeti",
        (Lang::En, "ck_storage_savings") => "Storage Summary",
        (Lang::Tr, "ck_free") => "Kullanılabilir",
        (Lang::En, "ck_free") => "Available",
        (Lang::Tr, "ck_swap") => "Disk Takası (Swap)",
        (Lang::En, "ck_swap") => "Swap Used",
        (Lang::Tr, "ck_ssd_free") => "Boş Disk Alanı",
        (Lang::En, "ck_ssd_free") => "Free Storage",
        (Lang::Tr, "ck_top_apps") => "En Çok Bellek Kullanan Uygulamalar",
        (Lang::En, "ck_top_apps") => "Top Memory Consumers",
        (Lang::Tr, "ck_sensors") => "Sıcaklık Sensörleri",
        (Lang::En, "ck_sensors") => "Temperature Sensors",
        (Lang::Tr, "ck_no_loaded") => "Şu an bellekte açık model yok.",
        (Lang::En, "ck_no_loaded") => "No models are currently loaded in memory.",
        (Lang::Tr, "ck_no_engines") => "Çalışan yerel yapay zeka uygulaması yok.",
        (Lang::En, "ck_no_engines") => "No active local AI engine detected.",
        (Lang::Tr, "ck_no_sensors") => "Okunabilir sıcaklık sensörü bulunamadı.",
        (Lang::En, "ck_no_sensors") => "No readable temperature sensors detected.",
        (Lang::Tr, "btn_unload_ai") => "Modelleri Kapat",
        (Lang::En, "btn_unload_ai") => "Unload Models",
        (Lang::Tr, "btn_clean_mem") => "Belleği Rahatlat...",
        (Lang::En, "btn_clean_mem") => "Free Memory...",
        (Lang::Tr, "btn_open_storage") => "Temizlik Araçları →",
        (Lang::En, "btn_open_storage") => "Open Cleanup →",
        (Lang::Tr, "btn_quit_app") => "Kapat",
        (Lang::En, "btn_quit_app") => "Quit",

        // Tab 2: Models (Modeller)
        (Lang::Tr, "md_inventory") => "Kurulu Modeller",
        (Lang::En, "md_inventory") => "Installed Models",
        (Lang::Tr, "md_empty_title") => "Kurulu yerel model bulunamadı",
        (Lang::En, "md_empty_title") => "No verified local models found",
        (Lang::Tr, "md_empty_step") => "Ollama, LM Studio, Hugging Face/MLX veya ~/Models klasörüne bir model indirdikten sonra Yenile'ye bas.",
        (Lang::En, "md_empty_step") => "Install a model in Ollama, LM Studio, Hugging Face/MLX, or ~/Models, then click Refresh.",
        (Lang::Tr, "md_state_loaded") => "Bellekte Açık",
        (Lang::En, "md_state_loaded") => "Loaded",
        (Lang::Tr, "md_state_disk") => "Diskte",
        (Lang::En, "md_state_disk") => "On Disk",
        (Lang::Tr, "md_path_inspector") => "Dosya Yolları ve Konum İnceleyici",
        (Lang::En, "md_path_inspector") => "File Paths & Location Inspector",
        (Lang::Tr, "md_path_hint") => "Gerçek disk yolunu görmek için yukarıdaki listeden bir modelde \"Dosya Yolu\"na bas.",
        (Lang::En, "md_path_hint") => "Click \"Path\" on any model above to inspect real disk paths and symlink targets.",
        (Lang::Tr, "md_kv_calc") => "Uyum Kontrolü ve Bellek Hesaplayıcı (GGUF / MLX)",
        (Lang::En, "md_kv_calc") => "Memory Fit & Context Calculator (GGUF vs. MLX)",
        (Lang::Tr, "btn_path") => "Dosya Yolu",
        (Lang::En, "btn_path") => "Path",
        (Lang::Tr, "btn_fit") => "Uyum Kontrolü",
        (Lang::En, "btn_fit") => "Fit Check",
        (Lang::Tr, "btn_finder") => "Finder'da Göster",
        (Lang::En, "btn_finder") => "Reveal in Finder",
        (Lang::Tr, "btn_copy_path") => "Yolu Kopyala",
        (Lang::En, "btn_copy_path") => "Copy Path",
        (Lang::Tr, "btn_safe_delete") => "Çöp'e Taşı",
        (Lang::En, "btn_safe_delete") => "Move to Trash",
        (Lang::Tr, "btn_clean_delete") => "Tamamen Sil",
        (Lang::En, "btn_clean_delete") => "Clean Delete",
        (Lang::Tr, "fit_comfortable") => "Rahat Çalışır",
        (Lang::En, "fit_comfortable") => "Comfortable",
        (Lang::Tr, "fit_tight") => "Sınırda",
        (Lang::En, "fit_tight") => "Tight",
        (Lang::Tr, "fit_does_not_fit") => "Belleğe Sığmaz",
        (Lang::En, "fit_does_not_fit") => "Does Not Fit",

        // Tab 3: Cleanup (Temizlik) — ALL cleaners & uninstallers in ONE place
        (Lang::Tr, "st_caches_title") => "Geliştirici ve Sistem Önbellekleri",
        (Lang::En, "st_caches_title") => "Developer & System Caches",
        (Lang::Tr, "st_large_title") => "Büyük Dosyalar (500 MB+)",
        (Lang::En, "st_large_title") => "Large Files (500 MB+)",
        (Lang::Tr, "st_apps_title") => "Uygulama Artıkları",
        (Lang::En, "st_apps_title") => "Application Leftovers",
        (Lang::Tr, "st_scan_btn") => "Yeniden Tara",
        (Lang::En, "st_scan_btn") => "Scan Again",
        (Lang::Tr, "st_trash_btn") => "Çöp'e Taşı...",
        (Lang::En, "st_trash_btn") => "Move to Trash...",
        (Lang::Tr, "st_inspect_leftovers") => "Artıkları Bul",
        (Lang::En, "st_inspect_leftovers") => "Find Leftovers",

        // Tab 4: AI Tuning (Yapay Zeka)
        (Lang::Tr, "ai_profiles_title") => "Hazır Hız ve Bellek Profilleri",
        (Lang::En, "ai_profiles_title") => "Speed & Memory Profiles",
        (Lang::Tr, "btn_apply_now") => "Uygula ve Ollama'yı Yeniden Başlat",
        (Lang::En, "btn_apply_now") => "Apply & Restart Ollama",
        (Lang::Tr, "btn_undo_last") => "Son Değişikliği Geri Al",
        (Lang::En, "btn_undo_last") => "Undo Last Change",
        (Lang::Tr, "btn_restore_all") => "Tümünü İlk Haline Döndür",
        (Lang::En, "btn_restore_all") => "Restore All to Original",
        (Lang::Tr, "btn_run_bench_before") => "İlk Ölçümü Yap",
        (Lang::En, "btn_run_bench_before") => "Measure Baseline",
        (Lang::Tr, "btn_run_bench_after") => "Tekrar Ölç ve Karşılaştır",
        (Lang::En, "btn_run_bench_after") => "Re-Measure & Compare",
        (Lang::Tr, "btn_reset_bench") => "Sıfırla",
        (Lang::En, "btn_reset_bench") => "Reset",
        (Lang::Tr, "btn_select") => "Seç",
        (Lang::En, "btn_select") => "Select",
        (Lang::Tr, "badge_selected") => "Seçili",
        (Lang::En, "badge_selected") => "Selected",

        // Tab 5: System (Sistem) — Preferences, Backups & Rollback, Startup Items
        (Lang::Tr, "sys_backups_title") => "Yedekler ve Geri Alma",
        (Lang::En, "sys_backups_title") => "Backups & Rollback History",
        (Lang::Tr, "sys_agents_title") => "Başlangıç Öğeleri",
        (Lang::En, "sys_agents_title") => "Startup Items (LaunchAgents)",
        (Lang::Tr, "prefs_general") => "Genel Ayarlar",
        (Lang::En, "prefs_general") => "General Preferences",
        (Lang::Tr, "prefs_menubar") => "Menü Çubuğu",
        (Lang::En, "prefs_menubar") => "Menu Bar",
        (Lang::Tr, "prefs_uninstall_title") => "EXIS'i Tamamen Kaldır",
        (Lang::En, "prefs_uninstall_title") => "Completely Uninstall EXIS",
        (Lang::Tr, "prefs_uninstall_desc") => "İstersen EXIS'in değiştirdiği ayarları önce ilk haline döndürür; kendi yapay zeka modellerine dokunmadan yalnızca EXIS dosyalarını temizler.",
        (Lang::En, "prefs_uninstall_desc") => "Optionally restores EXIS setting backups first and removes only EXIS-owned files while keeping your AI models untouched.",
        (Lang::Tr, "btn_open_uninstall") => "Kaldırma Önizlemesi...",
        (Lang::En, "btn_open_uninstall") => "Preview Removal...",
        (Lang::Tr, "btn_show_onboarding") => "Donanım Özetini Göster",
        (Lang::En, "btn_show_onboarding") => "Show Hardware Summary",
        (Lang::Tr, "legacy_title") => "Güvenlik Uyarısı: Eski Fan Yardımcısı Bulundu",
        (Lang::En, "legacy_title") => "Security Alert: Legacy Setuid Fan Helper Detected",
        (Lang::Tr, "btn_restore_auto") => "Otomatiğe Döndür",
        (Lang::En, "btn_restore_auto") => "Restore Automatic",
        (Lang::Tr, "btn_remove_helper") => "Eski Yardımcıyı Kaldır...",
        (Lang::En, "btn_remove_helper") => "Remove Legacy Helper...",

        // Tab 6: Diagnostics (Tanı)
        (Lang::Tr, "dbg_ports") => "Yerel Bağlantı Noktaları (127.0.0.1)",
        (Lang::En, "dbg_ports") => "Local Service Ports (127.0.0.1)",
        (Lang::Tr, "dbg_report") => "Sistem Tanı Raporu",
        (Lang::En, "dbg_report") => "System Diagnostic Report",
        (Lang::Tr, "btn_activity_monitor") => "Etkinlik Monitörü",
        (Lang::En, "btn_activity_monitor") => "Activity Monitor",
        (Lang::Tr, "btn_copy_report") => "Raporu Kopyala",
        (Lang::En, "btn_copy_report") => "Copy Report",

        // Footer
        (Lang::Tr, "footer_live") => "Canlı · Çevrimdışı",
        (Lang::En, "footer_live") => "Live · Offline",
        (Lang::Tr, "btn_hide") => "Gizle",
        (Lang::En, "btn_hide") => "Hide",

        _ => "",
    }
}
