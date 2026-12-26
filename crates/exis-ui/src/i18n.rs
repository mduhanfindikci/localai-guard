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

/// Natural macOS Turkish & English UI dictionary.
/// Written natively in Turkish (not literal translations from English) matching macOS System Settings tone.
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // 6 Sidebar tabs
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

        // Sidebar groups
        (Lang::Tr, "sb_workspace") => "Çalışma Alanı",
        (Lang::En, "sb_workspace") => "Workspace",
        (Lang::Tr, "sb_manage") => "Yönetim",
        (Lang::En, "sb_manage") => "Management",

        // Page subtitles
        (Lang::Tr, "sub_cockpit") => "Bellek, sıcaklık, depolama ve açık modellerin anlık durumu.",
        (Lang::En, "sub_cockpit") => "Live memory, thermal, storage, and active model status.",
        (Lang::Tr, "sub_models") => "Bilgisayarındaki yerel modelleri tek listeden yönet.",
        (Lang::En, "sub_models") => "Manage all local AI models from one unified inventory.",
        (Lang::Tr, "sub_storage") => "Önbellekleri, büyük dosyaları ve uygulama artıklarını güvenle Çöp Sepeti'ne taşı.",
        (Lang::En, "sub_storage") => "Safely move caches, large files, and app leftovers to macOS Trash.",
        (Lang::Tr, "sub_tuning") => "Ollama hızını tek tıkla ayarla, farkı canlı testle doğrula.",
        (Lang::En, "sub_tuning") => "Tune Ollama speed in one click and verify with live benchmarks.",
        (Lang::Tr, "sub_system") => "Uygulama tercihleri, ayar yedekleri ve başlangıç öğeleri.",
        (Lang::En, "sub_system") => "App preferences, setting backups, and login startup items.",
        (Lang::Tr, "sub_debug") => "Yerel bağlantı noktaları ve kopyalanabilir teknik özet.",
        (Lang::En, "sub_debug") => "Local AI ports and copyable diagnostic summary.",

        // Common states & actions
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

        // Onboarding
        (Lang::Tr, "ob_title") => "EXIS'e Hoş Geldin",
        (Lang::En, "ob_title") => "Welcome to EXIS",
        (Lang::Tr, "ob_subtitle") => "Yönetici şifresi istemez. Tamamen çevrimdışı çalışır.",
        (Lang::En, "ob_subtitle") => "Zero-root. Runs 100% offline on this Mac.",
        (Lang::Tr, "ob_scanning") => "Donanım, bellek ve yerel model klasörleri inceleniyor...",
        (Lang::En, "ob_scanning") => "Scanning hardware, memory, and local model folders...",
        (Lang::Tr, "ob_hw_mirror") => "Donanım Özeti",
        (Lang::En, "ob_hw_mirror") => "Hardware Summary",
        (Lang::Tr, "ob_gpu_budget") => "Grafik Bellek Bütçesi",
        (Lang::En, "ob_gpu_budget") => "Metal GPU Budget",
        (Lang::Tr, "ob_real_free") => "Kullanılabilir Bellek",
        (Lang::En, "ob_real_free") => "Available Memory",
        (Lang::Tr, "ob_offline_badge") => "Çevrimdışı",
        (Lang::En, "ob_offline_badge") => "Offline",
        (Lang::Tr, "ob_finding_title") => "İlk İnceleme",
        (Lang::En, "ob_finding_title") => "Initial Findings",
        (Lang::Tr, "ob_sec_alert") => "Eski fan yardımcısı tespit edildi",
        (Lang::En, "ob_sec_alert") => "Legacy setuid fan helper detected",
        (Lang::Tr, "ob_sec_cta") => "Güvenle Kaldır...",
        (Lang::En, "ob_sec_cta") => "Safely Remove...",
        (Lang::Tr, "ob_models_cta") => "Modelleri Gör",
        (Lang::En, "ob_models_cta") => "View Models",
        (Lang::Tr, "ob_clean_title") => "Kurulu yerel model bulunmadı",
        (Lang::En, "ob_clean_title") => "No local AI models found yet",
        (Lang::Tr, "ob_clean_desc") => "Mac'in 7B–8B yerel modeller için uygun. İstersen doğrudan Genel Bakış'a veya Temizlik ekranına geçebilirsin.",
        (Lang::En, "ob_clean_desc") => "Your Mac is ready for 7B–8B local models. You can jump right into Overview or Cleanup.",
        (Lang::Tr, "ob_open_cockpit") => "Başla",
        (Lang::En, "ob_open_cockpit") => "Get Started",
        (Lang::Tr, "ob_skip") => "Geç",
        (Lang::En, "ob_skip") => "Skip",

        // Tab 1: Overview
        (Lang::Tr, "ck_memory") => "Bellek",
        (Lang::En, "ck_memory") => "Memory",
        (Lang::Tr, "ck_loaded_ai") => "Açık Modeller",
        (Lang::En, "ck_loaded_ai") => "Running Models",
        (Lang::Tr, "ck_hw_health") => "Sıcaklık",
        (Lang::En, "ck_hw_health") => "Thermal",
        (Lang::Tr, "ck_storage_savings") => "Depolama",
        (Lang::En, "ck_storage_savings") => "Storage",
        (Lang::Tr, "ck_free") => "Boş",
        (Lang::En, "ck_free") => "Available",
        (Lang::Tr, "ck_swap") => "Disk Takası",
        (Lang::En, "ck_swap") => "Swap",
        (Lang::Tr, "ck_ssd_free") => "Boş Alan",
        (Lang::En, "ck_ssd_free") => "Free Space",
        (Lang::Tr, "ck_top_apps") => "En Çok Bellek Kullananlar",
        (Lang::En, "ck_top_apps") => "Top Memory Apps",
        (Lang::Tr, "ck_sensors") => "Sıcaklık Sensörleri",
        (Lang::En, "ck_sensors") => "Temperature Sensors",
        (Lang::Tr, "ck_no_loaded") => "Bellekte açık model yok.",
        (Lang::En, "ck_no_loaded") => "No models loaded in memory.",
        (Lang::Tr, "ck_no_engines") => "Çalışan yapay zeka motoru yok.",
        (Lang::En, "ck_no_engines") => "No active local AI engine.",
        (Lang::Tr, "btn_unload_ai") => "Modelleri Kapat",
        (Lang::En, "btn_unload_ai") => "Unload Models",
        (Lang::Tr, "btn_clean_mem") => "Belleği Rahatlat...",
        (Lang::En, "btn_clean_mem") => "Free Memory...",
        (Lang::Tr, "btn_open_storage") => "Temizlik →",
        (Lang::En, "btn_open_storage") => "Cleanup →",
        (Lang::Tr, "btn_quit_app") => "Kapat",
        (Lang::En, "btn_quit_app") => "Quit",

        // Tab 2: Models
        (Lang::Tr, "md_inventory") => "Kurulu Modeller",
        (Lang::En, "md_inventory") => "Installed Models",
        (Lang::Tr, "md_empty_title") => "Kurulu yerel model bulunmadı",
        (Lang::En, "md_empty_title") => "No local models found",
        (Lang::Tr, "md_empty_step") => "Ollama, LM Studio, Hugging Face veya ~/Models klasörüne bir model indirdikten sonra Yenile'ye tıkla.",
        (Lang::En, "md_empty_step") => "Download a model in Ollama, LM Studio, Hugging Face, or ~/Models, then click Refresh.",
        (Lang::Tr, "md_state_loaded") => "Açık",
        (Lang::En, "md_state_loaded") => "Loaded",
        (Lang::Tr, "md_state_disk") => "Diskte",
        (Lang::En, "md_state_disk") => "On Disk",
        (Lang::Tr, "md_path_inspector") => "Dosya Konumu",
        (Lang::En, "md_path_inspector") => "File Locations",
        (Lang::Tr, "md_path_hint") => "Diskteki yolunu görmek istediğin modelin yanındaki Konum düğmesine tıkla.",
        (Lang::En, "md_path_hint") => "Click Location next to any model above to inspect its files and symlinks.",
        (Lang::Tr, "md_kv_calc") => "Bellek Uyumu ve Hesaplayıcı (GGUF / MLX)",
        (Lang::En, "md_kv_calc") => "Memory Fit & Context Calculator (GGUF / MLX)",
        (Lang::Tr, "btn_path") => "Konum",
        (Lang::En, "btn_path") => "Location",
        (Lang::Tr, "btn_fit") => "Uyum",
        (Lang::En, "btn_fit") => "Fit",
        (Lang::Tr, "btn_finder") => "Finder'da Göster",
        (Lang::En, "btn_finder") => "Reveal in Finder",
        (Lang::Tr, "btn_copy_path") => "Yolu Kopyala",
        (Lang::En, "btn_copy_path") => "Copy Path",
        (Lang::Tr, "btn_safe_delete") => "Çöp Sepeti'ne Taşı",
        (Lang::En, "btn_safe_delete") => "Move to Trash",
        (Lang::Tr, "btn_clean_delete") => "Sil",
        (Lang::En, "btn_clean_delete") => "Delete",
        (Lang::Tr, "fit_comfortable") => "Rahat Çalışır",
        (Lang::En, "fit_comfortable") => "Comfortable",
        (Lang::Tr, "fit_tight") => "Sınırda",
        (Lang::En, "fit_tight") => "Tight",
        (Lang::Tr, "fit_does_not_fit") => "Belleğe Sığmaz",
        (Lang::En, "fit_does_not_fit") => "Does Not Fit",

        // Tab 3: Cleanup
        (Lang::Tr, "st_caches_title") => "Geliştirici ve Uygulama Önbellekleri",
        (Lang::En, "st_caches_title") => "Developer & App Caches",
        (Lang::Tr, "st_large_title") => "Büyük Dosyalar (500 MB+)",
        (Lang::En, "st_large_title") => "Large Files (500 MB+)",
        (Lang::Tr, "st_apps_title") => "Uygulama Artıkları",
        (Lang::En, "st_apps_title") => "Application Leftovers",
        (Lang::Tr, "st_scan_btn") => "Yeniden Tara",
        (Lang::En, "st_scan_btn") => "Scan Again",
        (Lang::Tr, "st_trash_btn") => "Çöp Sepeti'ne Taşı...",
        (Lang::En, "st_trash_btn") => "Move to Trash...",
        (Lang::Tr, "st_inspect_leftovers") => "Artıkları Bul",
        (Lang::En, "st_inspect_leftovers") => "Find Leftovers",

        // Tab 4: AI Tuning
        (Lang::Tr, "ai_profiles_title") => "Hazır Profiller",
        (Lang::En, "ai_profiles_title") => "Preset Profiles",
        (Lang::Tr, "btn_apply_now") => "Uygula ve Ollama'yı Yeniden Başlat",
        (Lang::En, "btn_apply_now") => "Apply & Restart Ollama",
        (Lang::Tr, "btn_undo_last") => "Son Değişikliği Geri Al",
        (Lang::En, "btn_undo_last") => "Undo Last Change",
        (Lang::Tr, "btn_restore_all") => "Tümünü İlk Haline Döndür",
        (Lang::En, "btn_restore_all") => "Restore All to Original",
        (Lang::Tr, "btn_run_bench_before") => "İlk Ölçümü Yap",
        (Lang::En, "btn_run_bench_before") => "Measure Baseline",
        (Lang::Tr, "btn_run_bench_after") => "Tekrar Ölç",
        (Lang::En, "btn_run_bench_after") => "Re-Measure",
        (Lang::Tr, "btn_reset_bench") => "Sıfırla",
        (Lang::En, "btn_reset_bench") => "Reset",
        (Lang::Tr, "btn_select") => "Seç",
        (Lang::En, "btn_select") => "Select",
        (Lang::Tr, "badge_selected") => "Seçili",
        (Lang::En, "badge_selected") => "Selected",

        // Tab 5: System
        (Lang::Tr, "sys_backups_title") => "Yedekler ve Geri Alma",
        (Lang::En, "sys_backups_title") => "Backups & Rollback",
        (Lang::Tr, "sys_agents_title") => "Başlangıç Öğeleri",
        (Lang::En, "sys_agents_title") => "Startup Items",
        (Lang::Tr, "prefs_general") => "Genel",
        (Lang::En, "prefs_general") => "General",
        (Lang::Tr, "prefs_menubar") => "Menü Çubuğu",
        (Lang::En, "prefs_menubar") => "Menu Bar",
        (Lang::Tr, "prefs_uninstall_title") => "EXIS'i Tamamen Kaldır",
        (Lang::En, "prefs_uninstall_title") => "Completely Uninstall EXIS",
        (Lang::Tr, "prefs_uninstall_desc") => "Yalnızca EXIS dosyalarını kaldırır. Kendi modellerin ve kurulumların korunur.",
        (Lang::En, "prefs_uninstall_desc") => "Removes only EXIS files while keeping your AI models and installations untouched.",
        (Lang::Tr, "btn_open_uninstall") => "Kaldırma Önizlemesi...",
        (Lang::En, "btn_open_uninstall") => "Preview Removal...",
        (Lang::Tr, "btn_show_onboarding") => "Donanım Özeti",
        (Lang::En, "btn_show_onboarding") => "Hardware Summary",
        (Lang::Tr, "legacy_title") => "Güvenlik Uyarısı: Eski Fan Yardımcısı Bulundu",
        (Lang::En, "legacy_title") => "Security Alert: Legacy Setuid Fan Helper Detected",
        (Lang::Tr, "btn_restore_auto") => "Otomatiğe Döndür",
        (Lang::En, "btn_restore_auto") => "Restore Automatic",
        (Lang::Tr, "btn_remove_helper") => "Kaldır...",
        (Lang::En, "btn_remove_helper") => "Remove...",

        // Tab 6: Diagnostics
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
