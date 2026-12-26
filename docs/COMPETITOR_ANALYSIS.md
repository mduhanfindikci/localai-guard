# EXIS — Rakip ve Referans Analizi (Phase 5)

Bu analiz, Apple Silicon yerel AI ve macOS sistem araçları ekosistemindeki beş güçlü referans ürünü **kod veya görsel kopyalama yapmadan** inceleyerek EXIS'in özgün konumunu netleştirir.

## Karşılaştırma Tablosu

| Referans Ürün | Ne İyi? | Ne Zayıf? | EXIS'e Özgün Ne Alınmalı? |
| --- | --- | --- | --- |
| **exelban/stats** | macOS menü çubuğunda çok hafif, yerel AppKit hissi, sensör/RAM/CPU/GPU canlı izleme ve sade açık/koyu tema uyumu. | Yerel LLM farkındalığı yok (KV cache, Metal AI bütçesi, yüklü model veya Ollama/MLX bağlantısı yok); çok sayıda küçük menü widget'ı yeni kullanıcıyı yorabiliyor. | Menü çubuğu ve ana pencerenin **tek bir RAM ölçüm kaynağından** (`host_statistics64`) beslenmesi; sakin nötr macOS yüzeyleri ve `tabular-nums` sayısal kararlılık. |
| **llmfit** | Donanım RAM/VRAM'ine göre hangi LLM boyutlarının ve kuantizasyonlarının sığacağını hızlı ve şeffaf biçimde hesaplaması. | Terminal/statik tahmin odaklı; gerçek zamanlı macOS bellek baskısını, Metal `recommendedMaxWorkingSetSize` sınırını, aktif swap artışını veya yerel disk modellerini yönetmiyor. | `Total ≈ Weights + KV + Overhead` + Metal GPU çalışma kümesi bütçesiyle **Rahat / Zor / Sığmaz** teşhisi ve her uyarı için **tek somut uygulanabilir öneri**. |
| **LM Studio** | GGUF ve Apple Silicon MLX modellerini masaüstünde rahatça indirme, çalıştırma ve donanım yükünü görme; geliştirici dostu yerel OpenAI sunucusu. | Ağır Electron kabuğu; yalnızca kendi yönettiği modellere odaklanır, Ollama/Hugging Face/diğer araçlardaki dağınık disk alanını, paylaşılan blob'ları veya sistem termal durumunu birleştirmez. | Ollama, LM Studio, Hugging Face/MLX ve yerel GGUF klasörlerini **tek birleşik envanterde** gösterip gerçek dosya yolunu (`Bağ -> Hedef`) ve paylaşılan blob korumasını sunmak. |
| **Ollama** | Yerel model çalıştırmada en yaygın CLI ve yerel HTTP API (`/api/tags`, `/api/ps`, `/api/show`), basit model yönetimi ve düşük sürtünme. | Varsayılan `f16` KV cache ve LaunchAgent ortam değişkenleri teknik olmayan kullanıcı için gizli; hangi modelin swap'a düştüğü, tok/sn farkı veya plist yedeği/geri alması yerleşik değil. | **"Önce Ölç -> Öner -> Uygula -> Tekrar Ölç"** döngüsü + `0700` SHA-256 yedekli, fark önizlemeli ve sağlık kontrolünde otomatik geri alan `TransactionEngine`. |
| **Pearcleaner** | macOS uygulama kaldırmada tüm artık yolları (`Application Support`, `Caches`, `Preferences`, `Logs`, `LaunchAgents`) şeffafça listeleyip kullanıcı onayına sunması. | Genel uygulama kaldırıcıdır; yerel AI modellerinin paylaşılan katman (`ref_count`) yapısını veya EXIS'in yaptığı Ollama plist değişikliklerini orijinal yedeğe döndürmeyi bilmez. | Tek kaynak `ExisPaths` üzerinden **sıfır artıklı EXIS kaldırıcı**: önce EXIS ayarlarını geri yükleme seçeneği, kullanıcı AI modellerini varsayılan korumalı ayırma ve tam yol listesiyle temizleme. |

## EXIS'in Özgün Ürün Konumu

EXIS, bu beş alanın hiçbirini kopyalamadan üç temel ihtiyacı tek bir hafif, %90+ Rust macOS kokpitinde birleştirir:

1. **3 Saniyede Netlik:** Tek kaynaklı gerçek RAM, Metal GPU AI bütçesi, yüklü model ve sıcaklık/termal durum tek bakışta (okunamayan metrik asla sahte `0` olmaz).
2. **Ölçülebilir Hız ve Tasarruf:** KV/VRAM teşhisi + tekrarlanabilir `exis-bench` (tok/sn, TTFT, GPU oranı, swap artışı, sıcaklık farkı) + 5 hazır hız/az-token profili + %100 geri alınabilir atomik işlemler.
3. **Sıfır Korku, Sıfır Artık:** Fail-closed güvenlik (eski `setuid` fan yazmaları tüm katmanlarda kapalı), `PathGuard` + `ref_count` korumalı model silme ve tek tıkla sıfır artıklı tam kaldırma.
