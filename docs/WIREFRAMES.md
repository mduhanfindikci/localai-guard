# EXIS — Apple HIG Wireframe Taslakları (Phase 5)

Tüm ekranlar `docs/DESIGN_SYSTEM.md` kurallarına uyar:
- **Izgara:** Katı 8 px ızgara (`8 / 16 / 24 px`).
- **Tipografi:** `-apple-system` / SF Pro & SF Mono, tüm sayılarda `tabular-nums`.
- **Renk:** Nötr macOS semantik yüzeyleri (`window`, `sidebar`, `control`, `1px hairline`). Vurgu rengi yalnızca gerçek durum anlamı taşır (Yeşil = Rahat/Sağlıklı, Kehribar = Zor/Dikkat, Kırmızı = Sığmaz/Kritik).
- **Zorunlu 3 Durum:** Her ekranda **Yükleniyor**, **Boş** ve **Hata** durumları açıkça tanımlıdır.

---

## 1. İlk 30 Saniye Salt-Okunur Açılış (Onboarding)

> İlk açılışta hesap, e-posta, 5 adımlı tur veya `sudo` istemi yoktur. Tamamen salt-okunur tarama ile 10 saniyede kullanıcının kendi Mac'i hakkında somut değer üretir.

```text
+------------------------------------------------------------------------------+
| EXIS                                               [TR / EN]  [Kokpit'e Geç] |
+------------------------------------------------------------------------------+
|                                                                              |
|  [0-3 sn: Yükleniyor Durumu]                                                 |
|  Mac'iniz salt-okunur taranıyor...                                           |
|  Bellek, Metal GPU bütçesi, sensörler ve yerel AI dizinleri kontrol ediliyor |
|  [====================....................]                      [İptal Et]  |
|                                                                              |
|  [3-10 sn: Donanım Aynası — 24px dış boşluk, 16px kart içi]                  |
|  +------------------------------------------------------------------------+  |
|  | Apple M4  ·  16 GB Birleşik Bellek                                     |  |
|  | GPU AI Bütçesi: ~10.7 GB   |   Gerçek Boş: 6.4 GB   |  %100 Çevrimdışı |  |
|  | Önerilen Sınıf: 7B–8B (Q4) Rahat  ·  14B (Q4) Zor                      |  |
|  +------------------------------------------------------------------------+  |
|                                                                              |
|  [10-20 sn: En Değerli Tek Gerçek Bulgu — Öncelik Sırası A > B > C]          |
|  +------------------------------------------------------------------------+  |
|  | (Senaryo A - #1 Öncelik: Eski 4750 yardımcı varsa)                     |  |
|  | [KRİTİK] Eski setuid fan yardımcısı algılandı                          |  |
|  | /Library/Application Support/EXIS/exis-fan-helper (root:staff 4750)    |  |
|  | [ Şimdi Güvenle Kaldır... ]   [ Otomatiğe Döndür ]                     |  |
|  +------------------------------------------------------------------------+  |
|  | (Senaryo B: Modeller bulunduysa)                                       |  |
|  | Ollama ve LM Studio'da toplam 14.2 GB kaplayan 3 model bulundu.        |  |
|  | [ Model Haritasını ve Hız Önerisini Gör ]                              |  |
|  +------------------------------------------------------------------------+  |
|  | (Senaryo C: Boş / Temiz Mac)                                           |  |
|  | Yerel AI modeli bulunamadı. GPU bütçenizle 8B (Q4) rahat çalışır.      |  |
|  | [ Kurulum Rehberini Gör ]                                              |  |
|  +------------------------------------------------------------------------+  |
|                                                                              |
|  [Hata Durumu]: Telemetri okunamadı -> Teknik neden + [ Tekrar Dene ]        |
|                                                                              |
|  [20-30 sn]                                 [ Doğrudan Kokpit'e Geç ]        |
+------------------------------------------------------------------------------+
```

---

## 2. Kokpit (3 Saniye Kuralı)

> Kullanıcı pencereyi açtığında göz 3 saniyede sırayla şu 4 bilgiyi okur:
> `1. Bellek Durumu -> 2. Yüklü Model -> 3. Sıcaklık / Termal -> 4. Tek Kritik Uyarı + Tek Eylem`

```text
+------------------------------------------------------------------------------+
| EXIS  [Kokpit] [Modeller] [AI Ayarları] [Fan] [Tercihler] [Debug]  M4 · 16GB |
+------------------------------------------------------------------------------+
| [Varsa Tek Kritik Uyarı Bandı — örn. Eski 4750 yardımcı veya Yüksek Baskı]  |
| Eski setuid fan yardımcısı algılandı.      [Otomatiğe Döndür] [Kaldır...]   |
+------------------------------------------------------------------------------+
| 1. BELLEK (Tek Kaynak: host_statistics64)  | 2. YÜKLÜ MODEL & AI MOTORLARI   |
|    61.4%   9.82 GB / 16.00 GB   [Normal]   |    Ollama · llama3.1:8b (4.9GB) |
|    Boş: 6.18 GB · Swap: 0 B                |    GPU Bütçesi: 10.7 GB (Metal) |
|    [======= 16px hairline bar =======]     |    [Modeli İndir] [Temizle...]  |
+--------------------------------------------+---------------------------------+
| 3. SICAKLIK & SOĞUTMA (Salt-Okunur)        | 4. TAHMİNİ YEREL TASARRUF       |
|    44.2 °C  [Serin] · GPU: 41.8 °C         |    (İsteğe bağlı · %100 Lokal)  |
|    Fan 0: 1002 RPM (1000–4900)             |    Dışarı veri gönderilmez      |
|    (Fansız MacBook Air: Desteklenmiyor)    |    Örnek: 2.5M token ≈ $13.50   |
+--------------------------------------------+---------------------------------+
| EN ÇOK RAM TÜKETENLER (Sistem Gizli)       | SICAKLIK SENSÖRLERİ             |
| 1. Google Chrome   1.42 GB   [Kapat]       | CPU Core Average       44.2 °C  |
| 2. Visual Studio   0.98 GB   [Kapat]       | GPU Cluster Average    41.8 °C  |
+--------------------------------------------+---------------------------------+
| Durumlar:                                                                    |
| - Yükleniyor: Sade iskelet satırları + "Telemetri okunuyor..."               |
| - Boş: "Aktif yerel AI modeli yok — Modeller sekmesinden bir model seçin."   |
| - Hata: Teknik hata mesajı + [ Yeniden Dene ]                                |
+------------------------------------------------------------------------------+
| ● Canlı · 3sn · 03:20:14                        [Menü Çubuğuna Gizle] [⌘,]   |
+------------------------------------------------------------------------------+
```

---

## 3. Modeller (Birleşik Envanter, Dosya Yolu İnceleyici & Güvenli Silme)

```text
+------------------------------------------------------------------------------+
| BİRLEŞİK MODEL ENVANTERİ           [4 model · 18.6 GB net disk]   [Yenile]   |
+------------------------------------------------------------------------------+
| Model                  | Sağlayıcı   | Disk / Net      | Kuant  | Durum      |
|------------------------+-------------+-----------------+--------+------------|
| llama3.1:8b            | Ollama      | 4.9 GB (4.9 net)| Q4_K_M | [Yüklü]    |
|   [Sığma: Rahat]       |             | [Yol] [İndir] [Çöp/Sil] [Artıksız Sil]|
| qwen2.5-coder-14b      | LM Studio   | 8.4 GB (8.4 net)| Q4_K_M | [Diskte]   |
|   [Sığma: Zor]         |             | [Yol] [Çöp/Sil] [Artıksız Sil]        |
| mlx-community/Gemma-3  | MLX / HF    | 5.3 GB (2.1 net)| 4-bit  | [Diskte]   |
|   (3.2 GB ortak blob)  |             | [Yol] [Çöp/Sil] [Artıksız Sil]        |
+------------------------------------------------------------------------------+
| DOSYA YOLU İNCELEYİCİ                    [Finder'da Göster]  [Yolu Kopyala]  |
| ~/.cache/huggingface/hub/models--.../snapshots/abc/model.safetensors         |
|   -> ~/.cache/huggingface/hub/models--.../blobs/9f8e... (3.2 GB · Ortak)     |
+------------------------------------------------------------------------------+
| SİLME ONAY PENCERESİ (Modal — Varsayılan Güvenli / Çift Onaylı Artıksız)     |
| - Silinecek tam yollar listesi                                               |
| - Korunacak ortak blob'lar (ref_count > 1) ve hangi modellerin kullandığı    |
| - Gerçekten boşalacak net alan (tabular-nums)                                |
| - [ ] Kalıcı artıksız silmeyi ikinci kez onaylıyorum (yalnızca Clean modda)  |
|                                                   [İptal]  [Onayla ve Sil]   |
+------------------------------------------------------------------------------+
| Durumlar:                                                                    |
| - Yükleniyor: "Sağlayıcı dizinleri taranıyor..."                             |
| - Boş: "Doğrulanmış model bulunamadı" + ilk adım (Ollama / LM Studio / MLX)  |
| - Hata: "Envanter taraması başarısız: <neden>" + [ Tekrar Tara ]             |
+------------------------------------------------------------------------------+
```
