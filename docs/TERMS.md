# EXIS Kullanım Koşulları ve Fan Kontrolü Risk Bildirimi (Terms of Use)

**Lisans:** MIT License (bkz. [`LICENSE`](../LICENSE) ve [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md)).

## 1. "Olduğu Gibi" (AS IS) Kullanım

EXIS açık kaynaklı bir macOS yardımcı yazılımıdır ve MIT Lisansı koşulları altında "OLDUĞU GİBİ" (AS IS), açık veya zımni herhangi bir garanti verilmeksizin sunulmaktadır. Yazılımın kullanımıyla ilgili sorumluluk kullanıcıya aittir.

## 2. Donanım ve Fan Kontrolü Açık Risk Onayı

- **Güncel Sürüm (Salt-Okunur Güvenlik Koruması):** Bu sürümde eski `setuid` fan yardımcısı kurulumu ve tüm AppleSMC fan yazma (`set` / `watch`) yolları güvenlik nedeniyle tüm katmanlarda **kapalıdır**. Canlı sıcaklık ve fan RPM izleme tamamen salt-okunurdur.
- **İlerideki Ayrıcalıklı Fan Kontrolü (Developer ID + `SMAppService` + XPC):** Apple Developer ID sertifikasıyla imzalanmış kalıcı `SMAppService` + XPC servisi etkinleştirildiğinde dahi, macOS'un varsayılan fan eğrisini geçersiz kılmak donanım ısınması, termal kısılma (throttling) veya uzun vadeli fan aşınması riski taşır.
- Fan kontrolü etkinleştirildiğinde kullanıcı;
  1. Donanım sıcaklığının her zaman macOS'un yerel güvenlik sınırları içinde tutulması gerektiğini,
  2. Sensör okuma hatası veya aşırı sıcaklıkta EXIS'in fanları fail-closed olarak **macOS Otomatik** moduna döndürdüğünü,
  3. Fan hızı ayarlarının tamamen kendi açık onayı ve sorumluluğunda yapıldığını kabul eder.

## 3. Model Silme ve Yapılandırma Değişiklikleri

- EXIS, hiçbir kullanıcı modelini veya arka plan uygulamasını **açık kullanıcı onayı olmadan** kapatmaz ya da silmez.
- Varsayılan model silme kipi güvenli moddur (Ollama `/api/delete` veya **macOS Çöp Kutusu**). Kalıcı ve artıksız silme çift onay gerektirir ve birden fazla modelin paylaştığı blob'ları (`ref_count > 1`) korur.
- Ollama LaunchAgent plist ve AI ayar değişiklikleri yalnızca SHA-256 doğrulamalı `0700` yedek alındıktan ve fark (diff) kullanıcıya gösterildikten sonra atomik olarak uygulanır.
