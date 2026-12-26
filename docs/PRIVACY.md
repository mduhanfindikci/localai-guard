# EXIS Gizlilik Bildirimi (KVKK & Privacy Policy)

**Son güncelleme:** 2026  
**Uygulama Kimliği:** `com.mduhanfindikci.exis`

## 1. Temel İlke: Varsayılan %100 Çevrimdışı (Zero Telemetry)

EXIS varsayılan olarak **%100 çevrimdışı** çalışır.
- Dış sunuculara **hiçbir** kişisel veri, donanım seri numarası, model listesi, istem (prompt), kullanım metriği, analitik veya çökme raporu gönderilmez.
- Uygulamanın yaptığı tüm HTTP istekleri yalnızca yerel geri döngü arayüzüne (**`127.0.0.1`**, **`localhost`** veya **`[::1]`**) yöneliktir ve her istek öncesinde kod düzeyinde loopback doğrulamasından geçer.
- İsteğe bağlı internet özellikleri (ör. ileride eklenecek imzalı güncelleme denetimi) varsayılan olarak **kapalı** tutulur ve açık kullanıcı onayı olmadan etkinleştirilmez.

## 2. Cihaz İçinde Neler Okunur?

Yalnızca canlı sistem durumunu göstermek için bellek içinde salt-okunur olarak şu yerel veriler okunur:
- **Bellek ve Metal GPU:** `host_statistics64`, `sysctl` ve `MTLDevice.recommendedMaxWorkingSetSize` (Etkinlik Monitörü ile tek kaynaklı uyumlu RAM ve GPU AI bütçesi).
- **Sıcaklık ve Fan Sensörleri:** AppleSMC / IOKit üzerinden salt-okunur sensör ve fan RPM verileri.
- **Yerel AI Sağlayıcıları:** Yerel loopback API'leri (`Ollama :11434`, `LM Studio :1234`, yerel OpenAI uyumlu uç noktalar) ve yalnızca kullanıcının kendi ev dizinindeki izinli model klasörleri (`~/.ollama/models`, `~/.lmstudio/models`, `~/.cache/huggingface/hub`, `~/Models`, `~/jan`, `~/Library/Application Support/nomic.ai/GPT4All`, `~/.koboldcpp/models`).
- **Arka Plan Uygulamaları:** Yalnızca ad ve RAM kullanımı (uygulama içeriği, ekran görüntüsü, tuş vuruşu veya kişisel belge içerikleri **asla** okunmaz).

## 3. Cihaz İçinde Nerede Ne Saklanır?

EXIS'in diske yazdığı tüm dosyalar tek bir `ExisPaths` kaynağında tanımlıdır (ayrıntılar için bkz. [`docs/UNINSTALL.md`](UNINSTALL.md)):
- `~/.config/exis/config.json` — Uygulama tercihleri (dil, yenileme sıklığı, menü çubuğu seçenekleri).
- `~/Library/Application Support/com.mduhanfindikci.exis/backups/` (`0700` izinli) — EXIS'in dokunduğu Ollama/AI yapılandırmalarının SHA-256 doğrulamalı orijinal yedekleri.
- `~/Library/Application Support/com.mduhanfindikci.exis/journal.jsonl` (`0600` izinli) — Atomik geri alma işlem günlüğü.
- `~/Library/LaunchAgents/com.mduhanfindikci.exis.plist` — Yalnızca kullanıcı "Oturum açılışında başlat" seçeneğini etkinleştirirse oluşturulur.

## 4. 6698 Sayılı KVKK Kapsamında Bilgilendirme

EXIS herhangi bir veri sorumlusu sunucusuna kişisel veri aktarmaz, merkezi veri tabanında kayıt tutmaz, profilleme veya reklam takibi yapmaz. Cihazınızdaki tüm yerel EXIS dosyalarını dilediğiniz zaman **Tercihler → EXIS'i Tamamen Kaldır (Sıfır Artık)** akışıyla tek adımda ve sıfır artıkla silebilirsiniz.
