# EXIS — Apple Silicon İçin Yerel AI ve Sistem Kokpiti

> **3 Saniyede Netlik:** Mac'inizde gerçekte ne kadar RAM boş, Metal GPU AI bütçeniz nedir, Ollama / LM Studio / MLX / GGUF modelleriniz diskte nerede duruyor ve hangi ayar modelinizi gerçekten hızlandırır? — **%100 çevrimdışı, ~%94.5 Rust, sıfır artık**.

**[Read in English → `README.md`](README.md)**

---

## Neden EXIS?

Apple Silicon Mac'lerde yerel LLM çalıştırırken yanlış KV önbellek/bağlam ayarları modelleri sessizce takasa (swap) düşürür; farklı araçlardaki model katmanları diskte on gigabaytlarca alan kaplar.

EXIS, bulut hesabı, telemetri veya ağır Electron kabuğu olmadan üç somut değer sunar:

1. **Tek Kaynaklı Doğru Ölçüm:** Birleşik bellek doğrudan macOS Mach `host_statistics64` üzerinden Etkinlik Monitörü formülüyle `(Anonymous − Purgeable + Wired + Compressor) × page_size`, GPU bütçesi ise Metal `MTLDevice.recommendedMaxWorkingSetSize` ile okunur. Okunamayan sensörler asla sahte `0` gösterilmez; dürüstçe **Okunamıyor** veya **Desteklenmiyor** (`Metric<T>`) yazılır.
2. **Evrensel Model Envanteri ve Güvenli Silme:** **Ollama**, **LM Studio**, **MLX / Hugging Face Hub**, **llama.cpp / Jan / GPT4All / KoboldCpp** ve yerel OpenAI uyumlu sunucuları tek tabloda birleştirir. Gerçek disk yollarını (`Bağ → Hedef`) gösterir, Finder'da açar; varsayılan **Güvenli Kip** (Ollama `/api/delete` veya macOS Çöp Kutusu) veya çift onaylı **Artıksız Silme** ile `PathGuard` ve ortak blob `ref_count` koruması uygular.
3. **Ölçülebilir Hız ve %100 Geri Alınabilirlik:** Exact KV formülüyle **Rahat / Zor / Sığmaz** teşhisi koyar, `exis-bench` ile üretim/istem `tok/sn`, TTFT, GPU oranı, swap artışı ve ısı değişimini ölçer; 5 hazır hız/az-token profilini `0700` SHA-256 yedek + atomik `rename` + sağlık kontrolünde otomatik geri alma (`journal.jsonl`) ile uygular.

---

## 30 Saniyede Kurulum (Kaynak / Beta Derleme)

**Gereksinimler:** macOS 13.0+ (Apple Silicon), Rust (`rustup`), Xcode Command Line Tools.

```bash
git clone https://github.com/mduhanfindikci/exis.git
cd exis
./scripts/verify.sh          # cargo fmt, clippy (-D warnings) ve tüm birim testleri
./build-exis.sh              # EXIS.app ve DMG derler (Developer ID yoksa yerel BETA)
```

> **İmzalama Şeffaflığı:** Kamu dağıtımı için Apple Developer ID Application sertifikası, Hardened Runtime, notarization ve staple zorunludur. `./scripts/release-check.sh` sertifika yoksa çıktıyı açıkça **BETA** olarak işaretler ve kamu yayını üretmeden durur. İmzalı sürümler için Homebrew Cask şablonu [`packaging/homebrew/exis.rb`](packaging/homebrew/exis.rb) konumundadır.

---

## Uyumluluk, Güvenlik ve Gizlilik

- **Uyumluluk Matrisi (Dürüst Durum):** Mac mini M4 (macOS 26.7.4) üzerinde canlı doğrulandı; diğer Apple Silicon modelleri (M1/M2/M3/M5+, fansız MacBook Air) çalışma anı keşfi ve birim testleriyle koruma altındadır ([`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)).
- **Gizlilik (KVKK):** Varsayılan **%100 çevrimdışı** — yalnızca `127.0.0.1` / `localhost` ([`docs/PRIVACY.md`](docs/PRIVACY.md)).
- **Fan Güvenliği:** Eski `setuid` kurulumu ve tüm `set` / `watch` yazma yolları tüm katmanlarda kapalıdır; diskte eski `4750` yardımcı varsa yalnızca **Otomatiğe Döndür** ve onaylı **Kaldır** sunulur ([`docs/SECURITY_DAEMON_RFC.md`](docs/SECURITY_DAEMON_RFC.md)).
- **Sıfır Artıklı Kaldırma:** **Tercihler → EXIS'i Tamamen Kaldır** veya `./scripts/uninstall-exis.sh` ([`docs/UNINSTALL.md`](docs/UNINSTALL.md)). Kendi AI modelleriniz asla silinmez.
