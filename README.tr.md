# EXIS — Apple Silicon İçin Sıfır Root'lu Yerel AI, Depolama ve Sistem Kokpiti

> **3 Saniyede Netlik:** Mac'inizde gerçekte ne kadar birleşik bellek boş, Metal GPU AI bütçeniz nedir, 60 saniyelik RAM/ısı grafiği nasıl seyrediyor, Ollama / LM Studio / MLX / Hugging Face / GGUF modelleriniz diskte nerede duruyor, Xcode/Homebrew/Cargo/uygulama artıkları ne kadar yer kaplıyor ve başlangıç öğeleriniz neler? — **%100 çevrimdışı, ~%95 Rust, sıfır root, sıfır artık**.

**[Read in English → `README.md`](README.md)**

---

## Temel Özellikler (6 Sıfır-Root Sekme)

1. **Kokpit — Tek Kaynaklı Ölçüm, 60 sn Canlı Grafik ve Donanım Sağlığı:** Doğrudan macOS Mach `host_statistics64` üzerinden Etkinlik Monitörü formülüyle `(Anonymous − Purgeable + Wired + Compressor) × page_size` ve Metal `MTLDevice.recommendedMaxWorkingSetSize` okunur. Saf Rust inline SVG 60 saniyelik RAM % ve CPU °C grafikleri, MacBook Pil Sağlığı (`Metric::Unsupported` ile Mac mini'de sahte `0%` üretmeden gizlenir) ve aşağı açılır akordion CPU/GPU/Sistem/SSD sensörleri içerir.
2. **Modeller — Evrensel Envanter, Güvenli Silme ve GGUF vs. MLX Hesaplayıcı:** **Ollama**, **LM Studio**, **MLX / Hugging Face Hub**, **llama.cpp / Jan / GPT4All / KoboldCpp** ve yerel OpenAI uç noktalarını birleştirir. Dosya Yolu İnceleyici (`Bağ → Hedef`), **Rahat / Zor / Sığmaz** teşhisi, interaktif **GGUF Q4 ↔ Apple MLX 4-bit** bağlam bellek matrisi ve `PathGuard` + ortak blob `ref_count` korumalı güvenli/artıksız silme sunar.
3. **Depolama — Geliştirici/AI Önbellekleri, Büyük Dosyalar ve Uygulama Artıkları:** Xcode DerivedData, iOS DeviceSupport, Homebrew, Cargo, npm/pnpm/Yarn, pip/uv, geçici AI önbellekleri (model ağırlıklarına dokunmaz), `~/Downloads` & `~/Desktop` 500 MB+ büyük dosyalar ve Pearcleaner tarzı `/Applications/*.app` → `~/Library` artık temizliği. Tüm işlemler `PathGuard` doğrulamalıdır ve **yalnızca macOS Çöp Kutusu'na** taşır.
4. **AI Ayarları — Bilimsel İnce Ayar, Canlı Prompt Laboratuvarı ve Atomik Geri Alma:** 5 hız/az-token profili, bilimsel açıklamalı manuel Ollama ayarları, özel istem yazıp canlı yanıt ve Önce → Sonra `tok/sn` / TTFT / swap ölçümü yapan **Canlı Prompt & Hız Testi (`exis-bench`)**, ayrıca `0700` SHA-256 yedekli aktif geri alma yığını (`journal.jsonl`).
5. **Sistem — Başlangıç Öğeleri (`LaunchAgents`) ve Sıfır Artıklı Kaldırıcı:** Yalnızca kullanıcıya ait `~/Library/LaunchAgents` öğelerini geri alınabilir biçimde açıp kapatır; genel/menü çubuğu tercihleri ve kullanıcı AI modellerini koruyan tek tıkla sıfır artıklı EXIS kaldırıcı sunar.
6. **Debug — Yerel AI Port Tarayıcı ve Teşhis Raporu:** `127.0.0.1` yerel port/gecikme taraması, kopyalanabilir teşhis raporu ve Etkinlik Monitörü kısayolu.

---

## Kaynaktan Kurulum

**Gereksinimler:** macOS 13.0+ (Apple Silicon), Rust (`rustup`), Xcode Command Line Tools.

```bash
git clone https://github.com/mduhanfindikci/exis.git
cd exis
./scripts/verify.sh          # cargo fmt, clippy (-D warnings) ve tüm testler
./build-exis.sh              # EXIS.app ve DMG paketini dist/ klasörüne derler
```

## Dokümantasyon ve Lisans

- İngilizce ana dokümantasyon: [`README.md`](README.md), [`docs/SPEC.md`](docs/SPEC.md), [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md), [`docs/PRIVACY.md`](docs/PRIVACY.md), [`docs/TERMS.md`](docs/TERMS.md), [`docs/UNINSTALL.md`](docs/UNINSTALL.md), [`SECURITY.md`](SECURITY.md), [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Lisans:** MIT License ([`LICENSE`](LICENSE), [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)).
