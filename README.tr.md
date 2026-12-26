# EXIS — Apple Silicon İçin Sıfır Root'lu Yerel AI, Depolama ve Sistem Kokpiti

> **3 Saniyede Netlik:** Mac'inizde gerçekte ne kadar birleşik bellek boş, Metal GPU AI bütçeniz nedir, 60 saniyelik RAM/ısı grafiği nasıl seyrediyor, Ollama / LM Studio / MLX / Hugging Face / GGUF modelleriniz diskte nerede duruyor, Xcode/Homebrew/Cargo/uygulama artıkları ne kadar yer kaplıyor ve başlangıç öğeleriniz neler? — **%100 çevrimdışı, ~%95 Rust, sıfır root, sıfır artık**.

**[Read in English → `README.md`](README.md)**

---

## Temel Özellikler (6 Sıfır-Root Yan Menü Bölümü)

1. **Genel Bakış — Tek Kaynaklı Ölçüm, 60 sn Grafik ve Donanım Sağlığı:** macOS Sistem Ayarları düzeninde 3'lü üst özet şeridi (`Bellek`, `Sıcaklık`, `Depolama`), doğrudan Mach `host_statistics64` RAM ölçümü, Metal GPU bütçesi, saf Rust SVG 60 saniyelik RAM % ve CPU °C çizgileri, MacBook Pil Sağlığı ve akordion halinde Türkçeleştirilmiş sıcaklık sensörleri.
2. **Modeller — Evrensel Envanter, Güvenli Silme ve GGUF / MLX Hesaplayıcı:** **Ollama**, **LM Studio**, **MLX / Hugging Face**, **llama.cpp / Jan / GPT4All / KoboldCpp** ve yerel OpenAI uç noktalarını tek sade listede toplar. Ek araçlar akordion içinde açılır: **Dosya Konumu** (`Sembolik Bağ → Hedef`) ve **Bellek Uyumu / GGUF Q4 ↔ MLX 4-bit Hesaplayıcı**.
3. **Temizlik — Önbellekler, Büyük Dosyalar, Uygulama Artıkları ve EXIS Kaldırıcı:** Xcode, Homebrew, Cargo, npm/pnpm/Yarn, pip/uv, geçici AI ve tarayıcı/editör önbellekleri, 500 MB+ büyük dosyalar, uygulama artıkları ve kullanıcı AI modellerini koruyan sıfır artıklı EXIS kaldırıcı tek yerde toplanır. Tüm temizlikler `PathGuard` doğrulamalıdır ve **yalnızca macOS Çöp Sepeti'ne** taşır.
4. **Yapay Zeka — Hazır Profiller, Gelişmiş Ollama Ayarları ve Canlı Hız Testi:** Üstte 5 sade hız profili; akordionlarda gelişmiş Ollama servis/ince ayarları ve özel istem yazıp canlı yanıt + Önce/Sonra `tok/sn` ölçen **Canlı Hız ve Yanıt Testi (`exis-bench`)**.
5. **Sistem — Tercihler, Merkezi Yedekler ve Başlangıç Öğeleri:** Genel/Menü Çubuğu ayarları, EXIS'in yaptığı tüm değişikliklerin tek merkezde toplandığı **Yedekler ve Geri Alma (`journal.jsonl`)** ve güvenli `~/Library/LaunchAgents` başlangıç öğeleri yöneticisi.
6. **Tanı — Yerel Bağlantı Noktaları ve Teknik Rapor:** `127.0.0.1` yerel AI port/gecikme taraması, kopyalanabilir teknik özet ve Etkinlik Monitörü kısayolu.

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
