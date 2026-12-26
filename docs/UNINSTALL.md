# EXIS — Sıfır Artıklı Kaldırma Rehberi (Zero-Leftover Uninstall)

EXIS'in sisteminizde oluşturduğu her dosya ve klasör tek bir kaynakta (`crates/exis-macos/src/paths.rs` → `ExisPaths`) tanımlıdır.

## 1. Uygulama İçi Sıfır Artıklı Kaldırma (Önerilen)

1. EXIS içinde **Tercihler → EXIS'i Tamamen Kaldır (Sıfır Artık) → Kaldırma Önizlemesini Aç...** yolunu açın.
2. Önizleme penceresinde şu üç aşamayı açıkça görürsünüz:
   - **Adım 1 (İsteğe bağlı, varsayılan açık):** EXIS'in dokunduğu Ollama/AI ayarlarını SHA-256 doğrulamalı orijinal yedeklerden geri yükler.
   - **Adım 2 (Korunan Kullanıcı Verileri):** `~/.ollama`, `~/.lmstudio`, `~/.cache/huggingface`, `~/Models` ve `~/jan` dizinlerindeki kendi AI modelleriniz ve kurulumlarınız açıkça ayrı listelenir ve **asla silinmez**.
   - **Adım 3 (EXIS Dosyaları):** Yalnızca EXIS'e ait tüm konumlar şeffaf biçimde kaldırılır ve sonuç raporu gösterilir.

## 2. EXIS'e Ait Tüm Konumlar (`ExisPaths`)

| Konum | Açıklama |
| --- | --- |
| `~/.config/exis/` | EXIS uygulama tercihleri (`config.json`) |
| `~/.config/localai-guard/` | Eski sürümden kalma yapılandırma klasörü (varsa) |
| `~/Library/Application Support/com.mduhanfindikci.exis/` | `0700` yedekler (`backups/`) ve `journal.jsonl` |
| `~/Library/Preferences/com.mduhanfindikci.exis.plist` | macOS tercih plist dosyası (varsa) |
| `~/Library/Caches/com.mduhanfindikci.exis/` | WebKit / uygulama önbelleği |
| `~/Library/Logs/EXIS/` | Yerel günlükler (varsa) |
| `~/Library/LaunchAgents/com.mduhanfindikci.exis.plist` | Oturum başlangıç kaydı (varsa) |
| Keychain servisi `com.mduhanfindikci.exis` | Varsa yerel anahtar zinciri kaydı |
| `/Applications/EXIS.app` | Yalnızca kullanıcı seçerse macOS Çöp Kutusu'na taşınır |
| `/Library/Application Support/EXIS/exis-fan-helper` | Eski `4750` yardımcı diskte varsa yalnızca açık yönetici onayıyla kaldırılır |

## 3. Terminal Üzerinden Temiz Kaldırma

Uygulamayı açmadan kaldırmak için depo içindeki betiği inceleyip çalıştırabilirsiniz:

```bash
./scripts/uninstall-exis.sh
```
