# EXIS — Apple Silicon İçin Sıfır Root'lu Yerel AI ve Sistem Kokpiti

> **3 Saniyede Netlik:** Mac'inizde gerçekte ne kadar birleşik bellek boş, Metal GPU AI bütçeniz nedir, Ollama / LM Studio / MLX / Hugging Face / GGUF modelleriniz diskte nerede duruyor ve canlı termal/fan profilleriniz ne durumda? — **%100 çevrimdışı, ~%94,5 Rust, sıfır artık**.

**[Read in English → `README.md`](README.md)**

---

## Temel Özellikler

1. **Tek Kaynaklı Birleşik Bellek ve Metal GPU Ölçümü:** Doğrudan macOS Mach `host_statistics64` üzerinden Etkinlik Monitörü formülüyle `(Anonymous − Purgeable + Wired + Compressor) × page_size` ve Metal `MTLDevice.recommendedMaxWorkingSetSize` okunur. Okunamayan sensörler asla sahte `0` gösterilmez (`Metric<T>`).
2. **Evrensel Model Envanteri ve Güvenli Silme:** **Ollama**, **LM Studio**, **MLX / Hugging Face Hub**, **llama.cpp / Jan / GPT4All / KoboldCpp** ve yerel OpenAI uç noktaları tek tabloda birleşir. Gerçek disk yolları (`Bağ → Hedef`), Finder'da Göster, varsayılan **Güvenli Kip** (Ollama API / macOS Çöp Kutusu) ve `PathGuard` + ortak blob `ref_count` korumalı çift onaylı **Artıksız Silme** sunar.
3. **KV/VRAM Sığma Teşhisi, Benchmark ve Atomik Geri Alma:** Exact KV hesabı ile **Rahat / Zor / Sığmaz** teşhisi, `exis-bench` (üretim/istem `tok/sn`, TTFT, GPU oranı, swap artışı, ısı değişimi), 5 hız/az-token profili ve `0700` SHA-256 yedek + atomik `rename` + `journal.jsonl` geri alma motoru.
4. **Sıfır Root'lu Fan ve Termal Profiller:** Yönetici izni istemeden canlı AppleSMC/IOKit fan RPM, yük yüzdesi çubuğu, kategorili CPU/GPU/Bellek/Güç/SSD sensörleri, özel termal izleme profilleri ve yumuşak termal uyarı eşikleri (`90 °C` / `95 °C` / `98 °C`).
5. **Sıfır Artıklı Kaldırma:** **Tercihler → EXIS'i Tamamen Kaldır** veya [`scripts/uninstall-exis.sh`](scripts/uninstall-exis.sh) ile yalnızca EXIS dosyalarını temizler; kullanıcı AI modellerini (`~/.ollama`, `~/.lmstudio`, `~/.cache/huggingface`, `~/Models`, `~/jan`) korur.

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
