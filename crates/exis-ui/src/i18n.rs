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

/// Complete, natural Turkish & English UI copy dictionary.
/// Zero UI strings are hardcoded in view renderers.
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        // Fixed 6-tab order (Manifesto Phase 5): Kokpit, Modeller, AI Ayarları, Fan, Tercihler, Debug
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

        // Common states (Mandatory Loading / Empty / Error)
        (Lang::Tr, "state_loading") => "Salt-okunur telemetri okunuyor...",
        (Lang::En, "state_loading") => "Reading read-only telemetry...",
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
        (Lang::Tr, "ob_title") => "EXIS — Apple Silicon Yerel AI ve Sistem Kokpiti",
        (Lang::En, "ob_title") => "EXIS — Local AI & System Cockpit for Apple Silicon",
        (Lang::Tr, "ob_subtitle") => "Salt-okunur donanım analizi · %100 çevrimdışı (yalnızca localhost)",
        (Lang::En, "ob_subtitle") => "Read-only hardware scan · 100% offline (localhost only)",
        (Lang::Tr, "ob_scanning") => "Bellek, Metal GPU bütçesi, sensörler ve yerel AI klasörleri taranıyor...",
        (Lang::En, "ob_scanning") => "Scanning memory, Metal GPU budget, sensors, and local AI folders...",
        (Lang::Tr, "ob_hw_mirror") => "Donanım Aynası",
        (Lang::En, "ob_hw_mirror") => "Hardware Mirror",
        (Lang::Tr, "ob_gpu_budget") => "GPU AI Bütçesi (Metal)",
        (Lang::En, "ob_gpu_budget") => "GPU AI Budget (Metal)",
        (Lang::Tr, "ob_real_free") => "Gerçek Boş Bellek",
        (Lang::En, "ob_real_free") => "Real Free Memory",
        (Lang::Tr, "ob_offline_badge") => "%100 Çevrimdışı",
        (Lang::En, "ob_offline_badge") => "100% Offline",
        (Lang::Tr, "ob_finding_title") => "En Önemli Bulgu",
        (Lang::En, "ob_finding_title") => "Primary Finding",
        (Lang::Tr, "ob_sec_alert") => "Eski setuid fan yardımcısı algılandı",
        (Lang::En, "ob_sec_alert") => "Legacy setuid fan helper detected",
        (Lang::Tr, "ob_sec_cta") => "Şimdi Güvenle Kaldır...",
        (Lang::En, "ob_sec_cta") => "Safely Remove Now...",
        (Lang::Tr, "ob_models_cta") => "Model Haritasını ve Hız Önerisini Gör",
        (Lang::En, "ob_models_cta") => "View Model Map & Speed Advice",
        (Lang::Tr, "ob_clean_title") => "Yerel AI aracı veya modeli bulunamadı",
        (Lang::En, "ob_clean_title") => "No local AI runtime or models detected",
        (Lang::Tr, "ob_clean_desc") => "Bu Mac'in Metal GPU bütçesiyle 7B–8B (Q4) modellerle rahatça başlayabilirsiniz. İsterseniz doğrudan Kokpit'e geçin.",
        (Lang::En, "ob_clean_desc") => "Your Mac's Metal GPU budget is ready for 7B–8B (Q4) models. You can open the Cockpit right away.",
        (Lang::Tr, "ob_open_cockpit") => "Doğrudan Kokpit'e Geç",
        (Lang::En, "ob_open_cockpit") => "Go Directly to Cockpit",
        (Lang::Tr, "ob_skip") => "Kokpit'e Geç",
        (Lang::En, "ob_skip") => "Open Cockpit",

        // Cockpit (3-Second Clarity)
        (Lang::Tr, "ck_memory") => "Birleşik Bellek (RAM)",
        (Lang::En, "ck_memory") => "Unified Memory (RAM)",
        (Lang::Tr, "ck_loaded_ai") => "Yüklü Model ve AI Motorları",
        (Lang::En, "ck_loaded_ai") => "Loaded Models & AI Engines",
        (Lang::Tr, "ck_thermal") => "Sıcaklık ve Soğutma",
        (Lang::En, "ck_thermal") => "Temperature & Cooling",
        (Lang::Tr, "ck_savings") => "Tahmini Bulut Maliyeti Tasarrufu",
        (Lang::En, "ck_savings") => "Estimated Cloud API Savings",
        (Lang::Tr, "ck_free") => "Boş",
        (Lang::En, "ck_free") => "Free",
        (Lang::Tr, "ck_swap") => "Takas (Swap)",
        (Lang::En, "ck_swap") => "Swap",
        (Lang::Tr, "ck_ssd_free") => "SSD Boş",
        (Lang::En, "ck_ssd_free") => "SSD Free",
        (Lang::Tr, "ck_top_apps") => "En Çok RAM Tüketenler",
        (Lang::En, "ck_top_apps") => "Top Memory Consumers",
        (Lang::Tr, "ck_sensors") => "Sıcaklık Sensörleri",
        (Lang::En, "ck_sensors") => "Temperature Sensors",
        (Lang::Tr, "ck_no_loaded") => "Şu an bellekte yüklü AI modeli yok.",
        (Lang::En, "ck_no_loaded") => "No AI models are currently loaded in memory.",
        (Lang::Tr, "ck_no_engines") => "Aktif yerel AI motoru algılanmadı (Ollama, LM Studio, MLX, llama.cpp, ComfyUI).",
        (Lang::En, "ck_no_engines") => "No active local AI engine detected (Ollama, LM Studio, MLX, llama.cpp, ComfyUI).",
        (Lang::Tr, "ck_no_sensors") => "Okunabilir sıcaklık sensörü bulunamadı.",
        (Lang::En, "ck_no_sensors") => "No readable temperature sensors detected.",
        (Lang::Tr, "btn_unload_ai") => "Aktif Modelleri İndir",
        (Lang::En, "btn_unload_ai") => "Unload Active Models",
        (Lang::Tr, "btn_clean_mem") => "Belleği Temizle...",
        (Lang::En, "btn_clean_mem") => "Clean Memory...",
        (Lang::Tr, "btn_quit_app") => "Kapat",
        (Lang::En, "btn_quit_app") => "Quit",

        // Models tab
        (Lang::Tr, "md_inventory") => "Birleşik Model Envanteri",
        (Lang::En, "md_inventory") => "Unified Model Inventory",
        (Lang::Tr, "md_empty_title") => "Doğrulanmış yerel AI modeli bulunamadı",
        (Lang::En, "md_empty_title") => "No verified local AI models found",
        (Lang::Tr, "md_empty_step") => "Ollama, LM Studio, Hugging Face/MLX veya ~/Models klasörüne bir model ekledikten sonra Yenile'ye basın.",
        (Lang::En, "md_empty_step") => "Install a model in Ollama, LM Studio, Hugging Face/MLX, or ~/Models, then click Refresh.",
        (Lang::Tr, "md_state_loaded") => "Yüklü",
        (Lang::En, "md_state_loaded") => "Loaded",
        (Lang::Tr, "md_state_disk") => "Diskte",
        (Lang::En, "md_state_disk") => "On Disk",
        (Lang::Tr, "md_path_inspector") => "Dosya Yolu İnceleyici",
        (Lang::En, "md_path_inspector") => "File Path Inspector",
        (Lang::Tr, "md_path_hint") => "Gerçek disk yolunu ve sembolik bağ hedefini görmek için bir modelde \"Yol\" seçin.",
        (Lang::En, "md_path_hint") => "Select \"Path\" on any model to inspect real disk paths and symlink targets.",
        (Lang::Tr, "btn_path") => "Yol",
        (Lang::En, "btn_path") => "Path",
        (Lang::Tr, "btn_fit") => "Sığma",
        (Lang::En, "btn_fit") => "Fit",
        (Lang::Tr, "btn_finder") => "Finder'da Göster",
        (Lang::En, "btn_finder") => "Reveal in Finder",
        (Lang::Tr, "btn_copy_path") => "Yolu Kopyala",
        (Lang::En, "btn_copy_path") => "Copy Path",
        (Lang::Tr, "btn_safe_delete") => "Çöp Kutusu / Sil",
        (Lang::En, "btn_safe_delete") => "Trash / Delete",
        (Lang::Tr, "btn_clean_delete") => "Artıksız Sil",
        (Lang::En, "btn_clean_delete") => "Clean Delete",
        (Lang::Tr, "fit_comfortable") => "Rahat",
        (Lang::En, "fit_comfortable") => "Comfortable",
        (Lang::Tr, "fit_tight") => "Zor",
        (Lang::En, "fit_tight") => "Tight",
        (Lang::Tr, "fit_does_not_fit") => "Sığmaz",
        (Lang::En, "fit_does_not_fit") => "Does Not Fit",

        // AI Settings / Benchmark / Optimizer / Transactions
        (Lang::Tr, "ai_profiles_title") => "Hız ve Az Token Profilleri",
        (Lang::En, "ai_profiles_title") => "Speed & Low-Token Profiles",
        (Lang::Tr, "ai_ollama_title") => "Ollama Bellek ve KV Önbellek Ayarları",
        (Lang::En, "ai_ollama_title") => "Ollama Memory & KV Cache Settings",
        (Lang::Tr, "ai_bench_title") => "Ölçülebilir Hız Testi (Önce Ölç -> Uygula -> Tekrar Ölç)",
        (Lang::En, "ai_bench_title") => "Reproducible Benchmark (Measure -> Apply -> Re-Measure)",
        (Lang::Tr, "ai_journal_title") => "İşlem Günlüğü ve Atomik Geri Alma (journal.jsonl)",
        (Lang::En, "ai_journal_title") => "Transaction Journal & Atomic Rollback (journal.jsonl)",
        (Lang::Tr, "ai_journal_empty") => "EXIS henüz hiçbir sistem veya AI yapılandırma dosyasını değiştirmedi.",
        (Lang::En, "ai_journal_empty") => "EXIS has not modified any system or AI configuration files yet.",
        (Lang::Tr, "btn_preview_apply") => "Farkı Önizle ve Uygula...",
        (Lang::En, "btn_preview_apply") => "Preview Diff & Apply...",
        (Lang::Tr, "btn_undo_last") => "Son Değişikliği Geri Al",
        (Lang::En, "btn_undo_last") => "Undo Last Change",
        (Lang::Tr, "btn_restore_all") => "Tüm Ayarları Orijinale Döndür",
        (Lang::En, "btn_restore_all") => "Restore All Settings to Original",
        (Lang::Tr, "btn_run_bench") => "Hız Testini Çalıştır",
        (Lang::En, "btn_run_bench") => "Run Benchmark",
        (Lang::Tr, "btn_apply_profile") => "Profili Önizle",
        (Lang::En, "btn_apply_profile") => "Preview Profile",

        // Fan (Read-Only + Legacy 4750 Recovery)
        (Lang::Tr, "fan_readonly_title") => "Fan İzleme — Salt-Okunur Güvenlik Modu",
        (Lang::En, "fan_readonly_title") => "Fan Telemetry — Read-Only Security Hold",
        (Lang::Tr, "fan_readonly_desc") => "Eski setuid kurulumu ve tüm set/watch yazma yolları tüm katmanlarda kapalıdır. Manuel fan yazma yalnızca Developer ID imzalı SMAppService + XPC ile açılacaktır.",
        (Lang::En, "fan_readonly_desc") => "Legacy setuid installation and all set/watch write paths are disabled across every layer. Manual fan writes will return only with Developer ID signed SMAppService + XPC.",
        (Lang::Tr, "badge_readonly") => "Salt-Okunur",
        (Lang::En, "badge_readonly") => "Read-Only",
        (Lang::Tr, "fanless_badge") => "Pasif Soğutma (Fansız)",
        (Lang::En, "fanless_badge") => "Passive Cooling (Fanless)",
        (Lang::Tr, "legacy_title") => "Güvenlik Uyarısı: Eski Setuid Fan Yardımcısı Algılandı",
        (Lang::En, "legacy_title") => "Security Alert: Legacy Setuid Fan Helper Detected",
        (Lang::Tr, "btn_restore_auto") => "Otomatiğe Döndür",
        (Lang::En, "btn_restore_auto") => "Restore Automatic",
        (Lang::Tr, "btn_remove_helper") => "Eski Yardımcıyı Kaldır...",
        (Lang::En, "btn_remove_helper") => "Remove Legacy Helper...",

        // Preferences & Zero-Leftover Uninstaller
        (Lang::Tr, "prefs_general") => "Genel Tercihler",
        (Lang::En, "prefs_general") => "General Preferences",
        (Lang::Tr, "prefs_menubar") => "Menü Çubuğu Görünümü",
        (Lang::En, "prefs_menubar") => "Menu Bar Display",
        (Lang::Tr, "prefs_uninstall_title") => "EXIS'i Tamamen Kaldır (Sıfır Artık)",
        (Lang::En, "prefs_uninstall_title") => "Completely Uninstall EXIS (Zero Leftovers)",
        (Lang::Tr, "prefs_uninstall_desc") => "EXIS'in dokunduğu AI ayarlarını orijinaline döndürür, kullanıcı modellerinize dokunmadan yalnızca EXIS dosyalarını şeffaf yol listesiyle temizler.",
        (Lang::En, "prefs_uninstall_desc") => "Optionally restores EXIS AI settings to original backups and removes only EXIS-owned files transparently while keeping your AI models untouched.",
        (Lang::Tr, "btn_open_uninstall") => "Kaldırma Önizlemesini Aç...",
        (Lang::En, "btn_open_uninstall") => "Open Uninstall Preview...",
        (Lang::Tr, "btn_show_onboarding") => "İlk Açılış Özetini Tekrar Göster",
        (Lang::En, "btn_show_onboarding") => "Show Hardware Welcome Again",

        // Debug
        (Lang::Tr, "dbg_ports") => "Yerel AI Port ve Gecikme Tarayıcısı (127.0.0.1)",
        (Lang::En, "dbg_ports") => "Local AI Port & Latency Scanner (127.0.0.1)",
        (Lang::Tr, "dbg_report") => "Ayrıntılı Sistem ve AI Teşhis Raporu",
        (Lang::En, "dbg_report") => "Detailed System & Local AI Diagnostic Report",
        (Lang::Tr, "btn_activity_monitor") => "Etkinlik Monitörü'nü Aç",
        (Lang::En, "btn_activity_monitor") => "Open Activity Monitor",
        (Lang::Tr, "btn_copy_report") => "Raporu Kopyala",
        (Lang::En, "btn_copy_report") => "Copy Report",

        // Footer
        (Lang::Tr, "footer_live") => "Canlı · %100 Çevrimdışı",
        (Lang::En, "footer_live") => "Live · 100% Offline",
        (Lang::Tr, "btn_hide") => "Menü Çubuğuna Gizle",
        (Lang::En, "btn_hide") => "Hide to Menu Bar",

        _ => "",
    }
}
