const { invoke } = window.__TAURI__.core;
    const { listen } = window.__TAURI__.event;

    let cfg = null;
    let appVersion = '2.5.1';
    let lastFocusedBeforeModal = null;
    let lastSnap = null;
    let lastTuning = null;
    let lastReport = '';
    const ramHistory = [];
    let timer = null;
    let activeTab = 'cockpit';

    const elCache = Object.create(null);
    const prevText = Object.create(null);
    const prevHtml = Object.create(null);
    let chartPoly = null;
    let chartLine = null;
    let lastChartPts = '';
    let prevSensorLayoutKey = '';
    let sensorValCells = [];
    let prevSensorVals = [];
    let prevSensorClasses = [];

    function $(id) {
      return elCache[id] || (elCache[id] = document.getElementById(id));
    }

    function setText(id, val) {
      const s = String(val);
      if (prevText[id] === s) return;
      prevText[id] = s;
      const el = $(id);
      if (el) el.textContent = s;
    }

    function setHtml(id, html) {
      if (prevHtml[id] === html) return;
      prevHtml[id] = html;
      const el = $(id);
      if (el) el.innerHTML = html;
    }

    function resetDomMemo() {
      for (const k in prevText) delete prevText[k];
      for (const k in prevHtml) delete prevHtml[k];
      prevSensorLayoutKey = '';
      sensorValCells = [];
      prevSensorVals = [];
      prevSensorClasses = [];
    }

    const SENSOR_ICONS = {
      wifi: '<svg class="u-s43 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01"/></svg>',
      cpu:  '<svg class="u-s44 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/></svg>',
      gpu:  '<svg class="u-s45 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="6" width="18" height="12" rx="2"/><circle cx="9" cy="12" r="2.5"/><path d="M15 10h3M15 14h3"/></svg>',
      mem:  '<svg class="u-s46 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="7" width="18" height="10" rx="2"/><path d="M7 11v2M11 11v2M15 11v2"/></svg>',
      power:'<svg class="u-s47 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v10M18.4 6.6a9 9 0 1 1-12.8 0"/></svg>',
      ssd:  '<svg class="u-s48 ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 15h10M7 10h2"/></svg>'
    };

    const I18N = {
      tr: {
        tCockpit: 'Kokpit', tFan: 'Fan Kontrolü', tModels: 'Modeller', tTuning: 'AI Ayarları', tDebug: 'Debug & Rapor', tPrefs: 'Tercihler',
        btnHide: 'Menü çubuğuna gizle', btnPrefs: 'Tercihler...', btnCustom: 'Özel...', btnUnload: 'AI Modelini Temizle', btnCleanMem: 'Belleği Temizle',
        ramTitle: 'Birleşik Bellek (RAM)', tempTitle: 'Çip Sıcaklığı', fanTitle: 'Fan & Soğutma',
        enginesTitle: 'Yerel AI Motorları & Bellek Yönetimi', topAppsTitle: 'En Çok RAM Kullanan Uygulamalar',
        sensorsTitle: 'Sıcaklık Sensörleri', colSensor: 'Sensör', colValue: 'Değer', readingSensors: 'Sensörler okunuyor...', noSensors: 'Sensör bulunamadı.',
        scanning: 'Taranıyor...', freeLbl: 'Boş', ssdFreeLbl: 'SSD Boş', sensorsUnit: 'sensör',
        sysHidden: 'Sistem gizli', sysAll: 'Tümü', btnQuit: 'Kapat',
        noEngines: 'Aktif yerel AI motoru algılanmadı (Ollama, LM Studio, MLX, llama.cpp, ComfyUI).',
        pressureNormal: 'Normal', pressureWarn: 'Uyarı', pressureCrit: 'Kritik', pressureUnknown: 'Bilinmiyor', msgSaveErr: 'Ayarlar kaydedilemedi',
        metricUnavailable: 'Okunamıyor', metricUnsupported: 'Desteklenmiyor',
        tempNa: 'Okunamıyor', tempCool: 'Serin', tempNormal: 'Normal', tempWarm: 'Sıcak', tempHot: 'Soğut!',
        fitTitle: 'Genel Boyut Rehberi (Q4)', installedTitle: 'Kurulu Ollama Modelleri', btnRefresh: 'Yenile',
        catalogTitle: 'Popüler Yerel AI Modelleri (Bu Mac\'e Uygunluk)', availLbl: 'Kullanılabilir',
        fitOk: 'Rahat', fitSwap: 'Swap Riski', fitLow: 'Yetersiz', btnCmd: 'Komut',
        noInstalledModels: 'Kurulu Ollama modeli bulunamadı.',
        fitTooltip: 'Aktif yüklü model RAM\'i geri kazanılabilir sayılır. KV Cache çarpanı: {kv} (x{mult})',
        fanSafetyBannerHtml: '<strong>Güvenlik Kilidi Aktif:</strong> Çip sıcaklığı 88°C eşiğine ulaştığı için maksimum soğutma devrede.',
        fanReadOnlyTitle: 'Fan Kontrolü Salt-Okunur Modda (Güvenlik Koruması)',
        fanReadOnlyDesc: 'Eski setuid yardımcı kurulumu ve tüm devir yazma (set/watch) yolları güvenlik gereği tüm katmanlarda kapatılmıştır. Apple Developer ID imzalı SMAppService + XPC servisi hazır olana kadar canlı sıcaklık ve RPM izleme salt-okunur çalışır.',
        badgeReadOnly: 'Salt-Okunur', btnRestoreAuto: 'Otomatiğe Döndür', fanEditorTitle: 'Fan İzleme (Salt-Okunur)', fanlessTitle: 'Fansız Mac Modeli (Pasif Soğutma)', fanlessDesc: 'Bu Mac modelinde donanım fanı bulunmuyor. Sıcaklık sensörleri ve bellek koruması canlı çalışmaya devam eder.', fanlessBadge: 'Pasif Soğutma', fanlessShort: 'Fansız',
        fanReadOnlyDetailsHtml: '• Canlı fan devri ve tüm AppleSMC / IOKit sıcaklık sensörleri yönetici izni olmadan okunur.<br/>• Manuel RPM ayarı ve özel eğri yazma, Apple Developer ID imzalı <strong>SMAppService + XPC</strong> mimarisiyle (Team ID &amp; Bundle ID doğrulamalı) yeniden açılacaktır.',
        bannerSensorFault: 'Sensör okuma hatası: Güvenlik için fanlar macOS Otomatik moduna döndürüldü.',
        bannerHelperError: 'Fan yardımcısı hatası: Güvenlik için macOS Otomatik modu devrede.',
        legacyHelperWarnTitle: 'Güvenlik Uyarısı: Eski Setuid Fan Yardımcısı Algılandı',
        legacyHelperWarnDesc: 'Diskte eski setuid fan yardımcısı kurulu. EXIS güvenlik için bu ikiliyle devir yazmaz veya watchdog başlatmaz. Yalnızca fanları otomatiğe döndürebilir ve yardımcıyı kaldırabilirsiniz.',
        btnRemoveHelper: 'Eski Yardımcıyı Kaldır...',
        hwSafetyTitle: 'Donanım Güvenliği',
        hwSafetyHtml: '• EXIS şu an hiçbir AppleSMC fan yazma (<code>set</code> / <code>watch</code>) komutu çalıştırmaz.<br/>• Diskte eski bir <code>setuid</code> yardımcı (<code>4750</code> / <code>4755</code>) algılanırsa yalnızca <strong>Otomatiğe Döndür</strong> ve onaylı <strong>Eski Yardımcıyı Kaldır</strong> eylemleri sunulur.<br/>• Kalıcı mimari tasarımı: <code>docs/SECURITY_DAEMON_RFC.md</code> (SMAppService + XPC).',
        removeHelperTitle: 'Eski Fan Yardımcısını Kaldır',
        removeHelperDesc: 'Doğrulanmış sabit yoldaki eski setuid yardımcısı kaldırılacak. Güvenli ise öncelikle tüm fanlar macOS Otomatik moduna döndürülür.',
        btnConfirmRemoveHelper: 'Onayla ve Kaldır',
        msgAutoRestored: 'Fanlar macOS Otomatik moduna döndürüldü.',
        msgHelperRemoved: 'Eski fan yardımcısı başarıyla kaldırıldı.',
        auditPathLbl: 'Yol', auditOwnerLbl: 'Sahip', auditModeLbl: 'İzin', auditSymlinkYes: 'UYARI: Sembolik bağ (çalıştırılmaz)', auditSymlinkNo: 'Normal dosya',
        fanModeAutoHtml: '<strong>Otomatik (macOS)</strong> — Sistem sıcaklığa göre yönetir',
        fanModeFixedHtml: '<strong>Sabit devir değeri</strong>',
        fanModeSensorHtml: '<strong>Sensör-bazlı değer</strong>',
        lblTrackSensor: 'Takip edilecek sensör:', lblStartTemp: 'Hızlanmaya başlama (°C):', lblMaxTemp: 'Maksimum hız sıcaklığı (°C):',
        btnApply: 'Uygula', btnSaveAsProfile: 'Profil Olarak Kaydet...',
        autoCoolTitle: 'Otomatik Geçiş & Termal Koruma', lblAutoRule: 'Otomatik Geçiş Kuralı', lblSingleChoice: 'Tek seçim', optAsOff: 'Kapalı', optAsAi: 'Yerel AI Yükü', optAsStress: 'Ağır Sistem Yükü', lblThermalGuard: 'Termal Koruma Modu', lblGuardFloor: 'Denge: 2000 RPM', lblGuardOffShort: 'Kapalı', lblCockpitAutoSwitch: 'Otomatik Geçiş', lblCockpitThermal: 'Termal Koruma', tgDescOff: 'Yumuşak kademeli koruma kapalı. Yalnızca zorunlu 100°C acil donanım sınırı arka planda kilitli kalır.', optTgSoft: 'Yumuşak (95°C)', optTgBalanced: 'Dengeli (90°C)', optTgLate: 'Geç (98°C)', tgDescSoft: '95°C aşılınca kademeli (+300 RPM) yükselir, 86°C\'de 2000 RPM dengesinde kalır. 100°C acil sınır kilitlidir.', tgDescBalanced: '90°C aşılınca kademeli (+300 RPM) yükselir, 82°C\'de 2000 RPM dengesinde kalır. 100°C acil sınır kilitlidir.', tgDescLate: '98°C aşılınca kademeli (+300 RPM) yükselir, 88°C\'de 2000 RPM dengesinde kalır. 100°C acil sınır kilitlidir.', bannerRampingHtml: '<strong>Yumuşak Termal Koruma:</strong> Ortalama çip sıcaklığı eşiği aştığı için fan devri kademeli artırılıyor.', bannerHoldingHtml: '<strong>Termal Denge Aktif (2000 RPM):</strong> Çip hedef sıcaklığa indirildi; yük bitene kadar 2000 RPM tabanında tutuluyor.', bannerEmergencyHtml: '<strong>Acil Termal Koruma (100°C):</strong> Maksimum soğutma devrede; çip 95°C altına inince yumuşak kademeye geçer.',
        autoCoolAiTitle: 'Yerel AI yükü algılandığında soğutmayı aç',
        autoCoolAiDesc: 'Ollama, LM Studio, llama.cpp, Apple MLX veya ComfyUI aktif yük çalıştırdığında seçili profile geçer.',
        autoCoolStressTitle: 'Yüksek sistem stresi / yük altında soğutmayı aç',
        autoCoolStressDesc: 'CPU yükü %75\'i veya çip sıcaklığı 70°C\'yi geçtiğinde (render, derleme, oyun, AI) seçili profile geçer.',
        autoCoolProfileLbl: 'Tetiklendiğinde kullanılacak profil:',
        boostActive: 'Otomatik Soğutma Devrede', boostReady: 'Hazır · Beklemede', boostOff: 'Pasif',
        fanProfilesTitle: 'Fan Profilleri', btnCreateProfile: '+ Profil Oluştur', btnDelete: 'Sil', badgeActive: 'Aktif',
        presetAutoDesc: 'macOS otomatik eğrisi', presetFixedDesc: 'Sabit {rpm} RPM',
        tuningTitle: 'Ollama Bellek & Hız Optimizasyonu',
        lblFlashAttn: 'Flash Attention', descFlashAttn: 'Uzun bağlamda daha hızlı yanıt ve daha düşük VRAM',
        lblKvCache: 'KV Cache Tipi', descKvCache: 'q8_0 kalite kaybı olmadan yaklaşık %35 RAM tasarrufu sağlar',
        optKvF16: 'f16 (Varsayılan)', optKvQ8: 'q8_0 (Önerilen · 16 GB Mac)', optKvQ4: 'q4_0 (Maksimum Tasarruf)',
        lblKeepAlive: 'Model Bellekte Kalma (Keep-Alive)', descKeepAlive: 'İş bittikten sonra model RAM\'de ne kadar tutulsun',
        optKa0: '0 (Hemen İndir)', optKa5: '5 dakika', optKa15: '15 dakika', optKa30: '30 dakika',
        lblMaxModels: 'Aynı Anda Yüklü Maks. Model', descMaxModels: '16 GB Mac için 1 önerilir',
        optM1: '1 model', optM2: '2 model', optM3: '3 model',
        lblNumParallel: 'Paralel İstek Sayısı', descNumParallel: 'Tek kullanıcı için 1 en düşük bellek kullanımını verir',
        btnSaveRestart: 'Kaydet ve Ollama\'yı Yeniden Başlat', btnSaveOnly: 'Sadece Kaydet', btnRestorePlist: 'Geri Al',
        serviceCtrlTitle: 'Ollama Servis Kontrolü', btnStart: 'Başlat', btnRestart: 'Yeniden Başlat', btnStop: 'Durdur',
        envVerifyTitle: 'Aktif Ortam Değişkenleri (Canlı Doğrulama)',
        msgSavedRestarted: 'Kaydedildi ve Ollama yeniden başlatıldı.', msgSavedOnly: 'Ortam değişkenleri kaydedildi.',
        msgRestoredPlist: 'Ollama plist yedeği geri yüklendi ve servis yeniden başlatıldı.',
        portScannerTitle: 'Canlı Yerel AI Port & Gecikme Tarayıcı', btnScan: 'Tara',
        portOpen: 'Açık · {ms}ms', portClosed: 'Kapalı',
        sysToolsTitle: 'Sistem Araçları', btnActivityMonitor: 'Etkinlik Monitörünü Aç', btnCopyReport: 'Ayrıntılı Raporu Kopyala',
        diagReportTitle: 'Ayrıntılı Sistem & Yerel AI Durum Raporu',
        healthOk: 'Sağlıklı', healthWarn: 'Dikkat', healthCrit: 'Kritik',
        msgCopiedReport: 'Ayrıntılı durum raporu panoya kopyalandı.',
        subGeneral: 'Genel', subSensors: 'T° Sensörler', subMenuBar: 'Menü Çubuğu Gösterimi',
        prefAutoStart: 'Sistemle birlikte otomatik olarak başlat', prefDock: 'Dock\'ta uygulama simgesini göster',
        prefHideSys: 'macOS sistem süreçlerini listeden gizle', prefTheme: 'Görünüm (Tema)',
        optThemeSystem: 'Sistem (macOS Açık / Koyu)', optThemeDark: 'Koyu (Graphite)', optThemeLight: 'Açık (Light)',
        prefRefresh: 'Yenileme sıklığı', optRef2: '2 saniye (Canlı)', optRef3: '3 saniye (Dengeli)', optRef5: '5 saniye', optRef10: '10 saniye (Pil Dostu)',
        prefSwap: 'Swap uyarı eşiği', optOff: 'Kapalı', prefLang: 'Dil / Language',
        prefShortcutsHtml: 'Klavye kısayolları: <strong>⌘1–6</strong> Sekmeler · <strong>⌘R</strong> Yenile · <strong>⌘,</strong> Tercihler · <strong>⌘W</strong> Menü çubuğuna gizle',
        prefFahr: 'Fahrenheit (°F) sıcaklık ölçeğini kullan', prefPrecise: 'Hassas ondalık değer göster (örn. 45.4°C)',
        prefSensorNote: 'Sıcaklık sensörleri doğrudan AppleSMC donanım kayıtlarından ve IOKit üzerinden salt-okunur okunur.',
        prefBarRam: 'Üst çubukta RAM yüzdesini göster (örn. 54%)', prefBarTemp: 'Üst çubukta CPU sıcaklığını göster (örn. 46°C)',
        prefBarFan: 'Üst çubukta Fan devrini göster (örn. 1000rpm)', prefBarAi: 'Üst çubukta aktif AI model sayısını göster (örn. 1 AI)',
        prefBarNoteHtml: 'Üst çubuk simgesine <strong>sol tıklayarak</strong> pencereyi açıp gizleyebilir, <strong>sağ tıklayarak</strong> fan profillerine, bellek temizliğine ve Çıkış seçeneğine ulaşabilirsin.',
        liveLbl: 'Canlı izleme',
        cleanModalTitle: 'Belleği Temizle',
        cleanModalDesc: 'Kapatmak istediğin arka plan uygulamalarını seç. Uygulamalar verilerini koruyacak şekilde normal kapatma (Quit) sinyaliyle kapatılır.',
        cleanUnloadChk: 'Aktif yerel AI modellerini de bellekten temizle',
        cleanNone: 'Kapatılacak arka plan uygulaması algılanmadı.',
        cleanRunning: 'Seçilen uygulamalar kapatılıyor ve bellek temizleniyor...',
        cleanClosedApps: '{n} uygulama kapatıldı ({list})', cleanUnloaded: '{n} AI modeli indirildi',
        cleanReclaimed: '+{size} RAM açıldı', cleanNothingLeft: 'Kapatılacak uygulama kalmadı.',
        btnCancel: 'İptal', btnConfirmClean: 'Seçilenleri Kapat ve Temizle',
        fanPermTitle: 'Fan Kontrolü Yetki Bilgilendirmesi',
        fanPermDesc: 'macOS güvenliği gereği fan hızını değiştirmek için yalnızca tek seferlik yönetici izniyle küçük, açık kaynak bir yardımcı kurulur:',
        fanPermDetailsHtml: '<div><strong>Kurulum Yolu:</strong> <code class="path">/Library/Application Support/EXIS/exis-fan-helper</code></div><div><strong>Kapsam:</strong> Sadece <code>auto</code>, <code>auto-all</code>, <code>set &lt;fan&gt; &lt;rpm&gt;</code> ve <code>watch</code> komutlarını kabul eder; ağ erişimi yoktur.</div><div><strong>Koruma:</strong> Klasör <code>root:wheel (755)</code>, dosya <code>root:staff (4750)</code> ile kilitlenir; kademeli termal koruma, 100°C acil sınır, çökme watchdog\'u ve çıkışta Otomatik moda dönüş zorunludur.</div><div><strong>Geri Alma:</strong> İstediğin zaman <em>Fan Kontrolü → Yardımcıyı Kaldır</em> ile tamamen silebilirsin.</div>',
        btnDismiss: 'Vazgeç', btnAllowHelper: 'Anladım, İzin Ver',
        msgWaitAdmin: 'macOS yönetici izni bekleniyor...', msgHelperReady: 'Fan kontrolü etkinleştirildi. Artık şifresiz yönetebilirsiniz.',
        msgHelperErr: 'İptal edildi veya hata oluştu: {err}',
        presetModalTitle: 'Yeni Fan Profili Oluştur',
        presetModalDesc: 'Soldaki güncel fan ayarını istediğin zaman tek tıkla kullanabileceğin bir profil olarak kaydet.',
        lblProfileName: 'Profil Adı', phProfileName: 'Örn. Gece AI, Ağır Render, Sessiz Çalışma',
        btnCreateActivate: 'Oluştur ve Etkinleştir',
        errProfileName: 'Lütfen profil için bir ad yazın.',
        sumAuto: 'Mod: Otomatik (macOS)', sumFixed: 'Mod: Sabit Devir · {rpm} RPM', sumSensor: 'Mod: Sensör-Bazlı · {sensor} ({s}°C → {m}°C)',
        msgAutoApplied: 'Otomatik (macOS) modu uygulandı.', msgCustomApplied: 'Yeni fan ayarı uygulandı.',
        msgCustomNeedHelper: 'Kaydedildi. Uygulamak için üstten "Etkinleştir..." butonuna tıklayın.',
        msgProfileDeleted: '"{name}" profili silindi.', msgProfileCreated: '"{name}" profili oluşturuldu ve etkinleştirildi.',
        customFixedName: 'Özel Sabit ({rpm} RPM)', customSensorName: 'Özel Sensör ({s}-{m}°C)',
        repTitle: '=== EXIS v{ver} DURUM RAPORU ===',
        prefVersionNote: 'EXIS v{ver} · Sıfır telemetri (PRIVACY.md) · İmzalı otomatik güncelleyici Developer ID + Ed25519 anahtarıyla etkinleştirilecektir. Temiz kaldırma: ./scripts/uninstall-exis.sh',
        repHw: 'Donanım     ', repRam: 'RAM         ', repSwapGpu: 'Swap & GPU  ', repStorage: 'Depolama    ',
        repTemp: 'Sıcaklık    ', repCool: 'Soğutma     ', repEngines: 'AI Motorlar ', repLoaded: 'Aktif Model ',
        repInstalled: 'Kurulu Adet ', repPorts: 'Açık Portlar', repTuning: 'Ollama Ayar ', repTop: 'Ağır Uyg.   ', repAdvice: 'Değerlendirme',
        repNone: 'Yok', repNoEngines: 'Aktif motor yok', repNoModels: 'Yüklü model yok', repFanless: 'Fansız tasarım',
        repInstalledCnt: '{n} Ollama modeli', repSensorCnt: 'Sensör', repProfile: 'Profil', repPressure: 'Baskı',
        repAdviceOk: 'Sistem yerel AI çalıştırmak için uygun.',
        repAdviceRam: 'Yüksek bellek baskısı! Belleği Temizle ile arka plan uygulamalarını kapat.',
        repAdviceTemp: 'Çip sıcaklığı yüksek! AI Soğutma profilini aç.',
        unifiedModelsTitle: 'Birleşik Model Envanteri (Ollama, LM Studio, MLX / HF, GGUF)',
        modelDeleteTitle: 'Model Silme Onayı',
        modelDeleteSecondConfirm: 'Kalıcı ve artıksız silmeyi ikinci kez onaylıyorum (paylaşılan dosyalar korunur)',
        btnConfirmModelDelete: 'Onayla ve Sil',
        btnInspectPath: 'Yol', btnRevealFinder: 'Finder\'da Göster', btnCopyPath: 'Yolu Kopyala',
        btnSafeDelete: 'Çöp Kutusu / Sil', btnCleanDelete: 'Artıksız Sil',
        modelStateLoaded: 'Yüklü', modelStateDisk: 'Diskte',
        modelSharedProtected: 'Korunan ortak dosya ({n}):', modelNetReclaim: 'Net boşalacak alan',
        modelNoUnified: 'Ollama, LM Studio, Hugging Face/MLX veya yerel GGUF klasörlerinde doğrulanmış model bulunamadı.',
        modelPathEmpty: 'Bir modelde "Yol" düğmesine basarak gerçek disk konumunu ve sembolik bağ hedeflerini inceleyin.'
      },
      en: {
        tCockpit: 'Cockpit', tFan: 'Fan Control', tModels: 'Models', tTuning: 'AI Tuning', tDebug: 'Debug & Report', tPrefs: 'Preferences',
        btnHide: 'Hide to Menu Bar', btnPrefs: 'Preferences...', btnCustom: 'Custom...', btnUnload: 'Unload AI Model', btnCleanMem: 'Clean Memory',
        ramTitle: 'Unified Memory (RAM)', tempTitle: 'Chip Temperature', fanTitle: 'Fan & Cooling',
        enginesTitle: 'Local AI Engines & Memory', topAppsTitle: 'Top RAM Consumers',
        sensorsTitle: 'Temperature Sensors', colSensor: 'Sensor', colValue: 'Value', readingSensors: 'Reading sensors...', noSensors: 'No sensors detected.',
        scanning: 'Scanning...', freeLbl: 'Free', ssdFreeLbl: 'SSD Free', sensorsUnit: 'sensors',
        sysHidden: 'System hidden', sysAll: 'All', btnQuit: 'Quit',
        noEngines: 'No active local AI engine detected (Ollama, LM Studio, MLX, llama.cpp, ComfyUI).',
        pressureNormal: 'Normal', pressureWarn: 'Warning', pressureCrit: 'Critical', pressureUnknown: 'Unknown', msgSaveErr: 'Failed to save settings',
        metricUnavailable: 'Unavailable', metricUnsupported: 'Unsupported',
        tempNa: 'Unavailable', tempCool: 'Cool', tempNormal: 'Normal', tempWarm: 'Warm', tempHot: 'Cool Down!',
        fitTitle: 'Universal Size Guide (Q4)', installedTitle: 'Installed Ollama Models', btnRefresh: 'Refresh',
        catalogTitle: 'Popular Local AI Models (Fit for This Mac)', availLbl: 'Available',
        fitOk: 'Fits', fitSwap: 'Swap Risk', fitLow: 'Low RAM', btnCmd: 'Copy Cmd',
        noInstalledModels: 'No installed Ollama models found.',
        fitTooltip: 'Loaded model RAM is counted as reclaimable. KV Cache factor: {kv} (x{mult})',
        fanSafetyBannerHtml: '<strong>Safety Override Active:</strong> Chip reached 88°C threshold; emergency max cooling is engaged.',
        fanReadOnlyTitle: 'Fan Control in Read-Only Mode (Security Hold)',
        fanReadOnlyDesc: 'Legacy setuid helper installation and all fan write paths (set/watch) are disabled across every layer for security. Live temperature and RPM telemetry remains active in read-only mode until a Developer ID signed SMAppService + XPC daemon ships.',
        badgeReadOnly: 'Read-Only', btnRestoreAuto: 'Restore Automatic', fanEditorTitle: 'Fan Telemetry (Read-Only)', fanlessTitle: 'Fanless Mac Detected (Passive Cooling)', fanlessDesc: 'This Mac does not have a hardware fan. Temperature sensors and memory protection remain active.', fanlessBadge: 'Passive Cooling', fanlessShort: 'Fanless',
        fanReadOnlyDetailsHtml: '• Live fan RPM and AppleSMC / IOKit temperature sensors are read without administrator privileges.<br/>• Manual RPM and custom curves will return only with an Apple Developer ID signed <strong>SMAppService + XPC</strong> daemon verifying Team ID and Bundle ID.',
        bannerSensorFault: 'Sensor read fault: Fans restored to macOS Automatic mode for hardware safety.',
        bannerHelperError: 'Fan helper error: Fans kept in macOS Automatic mode for safety.',
        legacyHelperWarnTitle: 'Security Alert: Legacy Setuid Fan Helper Detected',
        legacyHelperWarnDesc: 'A legacy setuid fan helper is installed on disk. EXIS never invokes set or watch on it. You may only restore fans to macOS Automatic and remove the legacy helper.',
        btnRemoveHelper: 'Remove Legacy Helper...',
        hwSafetyTitle: 'Hardware Safety',
        hwSafetyHtml: '• EXIS executes zero AppleSMC fan write (<code>set</code> / <code>watch</code>) commands.<br/>• If a legacy <code>setuid</code> helper (<code>4750</code> / <code>4755</code>) exists on disk, only <strong>Restore Automatic</strong> and confirmed <strong>Remove Legacy Helper</strong> are exposed.<br/>• Permanent architecture RFC: <code>docs/SECURITY_DAEMON_RFC.md</code> (SMAppService + XPC).',
        removeHelperTitle: 'Remove Legacy Fan Helper',
        removeHelperDesc: 'The legacy setuid helper at the verified fixed path will be removed. If safe to execute, fans are restored to macOS Automatic first.',
        btnConfirmRemoveHelper: 'Confirm & Remove',
        msgAutoRestored: 'Fans restored to macOS Automatic mode.',
        msgHelperRemoved: 'Legacy fan helper removed cleanly.',
        auditPathLbl: 'Path', auditOwnerLbl: 'Owner', auditModeLbl: 'Mode', auditSymlinkYes: 'WARNING: Symlink (refused to execute)', auditSymlinkNo: 'Regular file',
        fanModeAutoHtml: '<strong>Automatic (macOS)</strong> — Managed dynamically by macOS',
        fanModeFixedHtml: '<strong>Fixed RPM value</strong>',
        fanModeSensorHtml: '<strong>Sensor-based curve</strong>',
        lblTrackSensor: 'Sensor to track:', lblStartTemp: 'Ramp start temp (°C):', lblMaxTemp: 'Max speed temp (°C):',
        btnApply: 'Apply', btnSaveAsProfile: 'Save as Profile...',
        autoCoolTitle: 'Auto-Switch & Thermal Guard', lblAutoRule: 'Auto-Switch Rule', lblSingleChoice: 'Single choice', optAsOff: 'Off', optAsAi: 'Local AI Load', optAsStress: 'Heavy Load', lblThermalGuard: 'Thermal Guard Mode', lblGuardFloor: 'Floor: 2000 RPM', lblGuardOffShort: 'Off', lblCockpitAutoSwitch: 'Auto-Switch', lblCockpitThermal: 'Thermal Guard', tgDescOff: 'Soft thermal ramp is off. Only the mandatory 100°C emergency hardware lock remains active.', optTgSoft: 'Soft (95°C)', optTgBalanced: 'Balanced (90°C)', optTgLate: 'Late (98°C)', tgDescSoft: 'Ramps gently (+300 RPM) at 95°C, settles to 2000 RPM at 86°C. 100°C hard emergency is always locked.', tgDescBalanced: 'Ramps gently (+300 RPM) at 90°C, settles to 2000 RPM at 82°C. 100°C hard emergency is always locked.', tgDescLate: 'Ramps gently (+300 RPM) at 98°C, settles to 2000 RPM at 88°C. 100°C hard emergency is always locked.', bannerRampingHtml: '<strong>Soft Thermal Guard:</strong> Average chip temperature exceeded threshold; ramping fan speed gradually.', bannerHoldingHtml: '<strong>Thermal Equilibrium (2000 RPM):</strong> Chip cooled to target; holding 2000 RPM floor until load ends.', bannerEmergencyHtml: '<strong>Emergency Thermal Lock (100°C):</strong> Max cooling engaged; returns to soft control below 95°C.',
        autoCoolAiTitle: 'Enable cooling on local AI workload',
        autoCoolAiDesc: 'Switches to the selected profile when Ollama, LM Studio, llama.cpp, Apple MLX, or ComfyUI runs an active workload.',
        autoCoolStressTitle: 'Enable cooling under heavy system load',
        autoCoolStressDesc: 'Switches to the selected profile when CPU exceeds 75% or chip temperature exceeds 70°C (rendering, builds, gaming, AI).',
        autoCoolProfileLbl: 'Profile to activate on trigger:',
        boostActive: 'Auto Cooling Active', boostReady: 'Armed · Standby', boostOff: 'Inactive',
        fanProfilesTitle: 'Fan Profiles', btnCreateProfile: '+ New Profile', btnDelete: 'Delete', badgeActive: 'Active',
        presetAutoDesc: 'macOS automatic curve', presetFixedDesc: 'Fixed {rpm} RPM',
        tuningTitle: 'Ollama Memory & Speed Tuning',
        lblFlashAttn: 'Flash Attention', descFlashAttn: 'Faster long-context inference with lower VRAM overhead',
        lblKvCache: 'KV Cache Type', descKvCache: 'q8_0 saves ~35% KV cache memory with negligible quality loss',
        optKvF16: 'f16 (Default)', optKvQ8: 'q8_0 (Recommended · 16 GB Mac)', optKvQ4: 'q4_0 (Maximum Savings)',
        lblKeepAlive: 'Model Keep-Alive', descKeepAlive: 'How long models remain loaded in RAM after a request',
        optKa0: '0 (Unload Immediately)', optKa5: '5 minutes', optKa15: '15 minutes', optKa30: '30 minutes',
        lblMaxModels: 'Max Loaded Models', descMaxModels: '1 is recommended for 16 GB Apple Silicon Macs',
        optM1: '1 model', optM2: '2 models', optM3: '3 models',
        lblNumParallel: 'Parallel Requests', descNumParallel: '1 gives the lowest memory footprint for single-user setups',
        btnSaveRestart: 'Save & Restart Ollama', btnSaveOnly: 'Save Only', btnRestorePlist: 'Restore Backup',
        serviceCtrlTitle: 'Ollama Service Control', btnStart: 'Start', btnRestart: 'Restart', btnStop: 'Stop',
        envVerifyTitle: 'Active Environment Variables (Live Check)',
        msgSavedRestarted: 'Saved and restarted Ollama.', msgSavedOnly: 'Environment variables saved.',
        msgRestoredPlist: 'Restored Ollama plist from backup and restarted service.',
        portScannerTitle: 'Live Local AI Port & Latency Scanner', btnScan: 'Scan',
        portOpen: 'Open · {ms}ms', portClosed: 'Closed',
        sysToolsTitle: 'System Utilities', btnActivityMonitor: 'Open Activity Monitor', btnCopyReport: 'Copy Full Report',
        diagReportTitle: 'Detailed System & Local AI Diagnostic Report',
        healthOk: 'Healthy', healthWarn: 'Caution', healthCrit: 'Critical',
        msgCopiedReport: 'Diagnostic report copied to clipboard.',
        subGeneral: 'General', subSensors: 'T° Sensors', subMenuBar: 'Menu Bar Display',
        prefAutoStart: 'Launch automatically at login', prefDock: 'Show app icon in Dock',
        prefHideSys: 'Hide macOS system processes from list', prefTheme: 'Appearance (Theme)',
        optThemeSystem: 'System (macOS Light / Dark)', optThemeDark: 'Dark (Graphite)', optThemeLight: 'Light',
        prefRefresh: 'Refresh interval', optRef2: '2 seconds (Live)', optRef3: '3 seconds (Balanced)', optRef5: '5 seconds', optRef10: '10 seconds (Eco)',
        prefSwap: 'Swap warning threshold', optOff: 'Off', prefLang: 'Language / Dil',
        prefShortcutsHtml: 'Keyboard shortcuts: <strong>⌘1–6</strong> Tabs · <strong>⌘R</strong> Refresh · <strong>⌘,</strong> Preferences · <strong>⌘W</strong> Hide to menu bar',
        prefFahr: 'Use Fahrenheit (°F) temperature scale', prefPrecise: 'Show decimal precision (e.g. 45.4°C)',
        prefSensorNote: 'Temperature sensors are read directly from AppleSMC hardware registers and IOKit in read-only mode.',
        prefBarRam: 'Show RAM percentage in menu bar (e.g. 54%)', prefBarTemp: 'Show CPU temperature in menu bar (e.g. 46°C)',
        prefBarFan: 'Show Fan speed in menu bar (e.g. 1000rpm)', prefBarAi: 'Show active AI engine count in menu bar (e.g. 1 AI)',
        prefBarNoteHtml: '<strong>Left-click</strong> the menu bar item to toggle this window; <strong>right-click</strong> for fan profiles, memory cleanup, and Quit.',
        liveLbl: 'Live',
        cleanModalTitle: 'Clean Memory',
        cleanModalDesc: 'Select background apps to close. Apps receive a standard macOS Quit signal so unsaved work is respected.',
        cleanUnloadChk: 'Also unload active local AI models from RAM',
        cleanNone: 'No quittable background apps detected.',
        cleanRunning: 'Closing selected apps and freeing memory...',
        cleanClosedApps: 'Closed {n} app(s) ({list})', cleanUnloaded: 'Unloaded {n} AI model(s)',
        cleanReclaimed: '+{size} RAM freed', cleanNothingLeft: 'No apps left to close.',
        btnCancel: 'Cancel', btnConfirmClean: 'Quit Selected & Clean',
        fanPermTitle: 'Fan Control Permission Notice',
        fanPermDesc: 'Due to macOS security, modifying fan speed requires installing a minimal open-source helper once with administrator privileges:',
        fanPermDetailsHtml: '<div><strong>Install Path:</strong> <code class="path">/Library/Application Support/EXIS/exis-fan-helper</code></div><div><strong>Scope:</strong> Accepts only <code>auto</code>, <code>auto-all</code>, <code>set &lt;fan&gt; &lt;rpm&gt;</code>, and <code>watch</code>; zero network access.</div><div><strong>Protection:</strong> Locked to <code>root:wheel (755)</code> dir and <code>root:staff (4750)</code> binary; enforces soft thermal protection, 100°C emergency lock, crash-safe watchdog, and auto-restore on exit.</div><div><strong>Removal:</strong> Uninstall anytime via <em>Fan Control → Remove Helper</em>.</div>',
        btnDismiss: 'Cancel', btnAllowHelper: 'Understood, Authorize',
        msgWaitAdmin: 'Waiting for macOS administrator authorization...', msgHelperReady: 'Fan control enabled. No password required going forward.',
        msgHelperErr: 'Cancelled or error: {err}',
        presetModalTitle: 'Create New Fan Profile',
        presetModalDesc: 'Save the current fan settings on the left as a reusable one-click profile.',
        lblProfileName: 'Profile Name', phProfileName: 'e.g. Night AI, Heavy Render, Quiet Work',
        btnCreateActivate: 'Create & Activate',
        errProfileName: 'Please enter a profile name.',
        sumAuto: 'Mode: Automatic (macOS)', sumFixed: 'Mode: Fixed RPM · {rpm} RPM', sumSensor: 'Mode: Sensor-Based · {sensor} ({s}°C → {m}°C)',
        msgAutoApplied: 'Automatic (macOS) mode applied.', msgCustomApplied: 'Custom fan setting applied.',
        msgCustomNeedHelper: 'Saved. Click "Enable..." above to apply hardware fan speed.',
        msgProfileDeleted: 'Deleted profile "{name}".', msgProfileCreated: 'Created and activated "{name}".',
        customFixedName: 'Custom Fixed ({rpm} RPM)', customSensorName: 'Custom Sensor ({s}-{m}°C)',
        repTitle: '=== EXIS v{ver} STATUS REPORT ===',
        prefVersionNote: 'EXIS v{ver} · Zero telemetry (PRIVACY.md) · Signed auto-updater will ship with Developer ID + Ed25519 signing. Clean uninstall: ./scripts/uninstall-exis.sh',
        repHw: 'Hardware    ', repRam: 'RAM         ', repSwapGpu: 'Swap & GPU  ', repStorage: 'Storage     ',
        repTemp: 'Temperature ', repCool: 'Cooling     ', repEngines: 'AI Engines  ', repLoaded: 'Loaded Model',
        repInstalled: 'Installed   ', repPorts: 'Open Ports  ', repTuning: 'Ollama Env  ', repTop: 'Top Apps    ', repAdvice: 'Assessment  ',
        repNone: 'None', repNoEngines: 'No active engines', repNoModels: 'No models loaded', repFanless: 'Fanless design',
        repInstalledCnt: '{n} Ollama model(s)', repSensorCnt: 'Sensors', repProfile: 'Profile', repPressure: 'Pressure',
        repAdviceOk: 'System is ready for local AI workloads.',
        repAdviceRam: 'High memory pressure! Use Clean Memory to close background apps.',
        repAdviceTemp: 'High chip temperature! Enable an active cooling profile.',
        unifiedModelsTitle: 'Unified Model Inventory (Ollama, LM Studio, MLX / HF, GGUF)',
        modelDeleteTitle: 'Confirm Model Deletion',
        modelDeleteSecondConfirm: 'I confirm permanent leftover-free deletion a second time (shared blobs stay protected)',
        btnConfirmModelDelete: 'Confirm & Delete',
        btnInspectPath: 'Path', btnRevealFinder: 'Reveal in Finder', btnCopyPath: 'Copy Path',
        btnSafeDelete: 'Trash / Delete', btnCleanDelete: 'Clean Delete',
        modelStateLoaded: 'Loaded', modelStateDisk: 'On Disk',
        modelSharedProtected: 'Protected shared file(s) ({n}):', modelNetReclaim: 'Net space reclaimed',
        modelNoUnified: 'No verified models found across Ollama, LM Studio, Hugging Face/MLX, or local GGUF directories.',
        modelPathEmpty: 'Select "Path" on any model to inspect real disk paths and symlink targets.'
      }
    };

    const BUILTIN_PRESET_NAMES = {
      tr: {
        auto: 'Otomatik (macOS)',
        quiet: 'Sessiz (1500 RPM)',
        ai_cool: 'Dengeli Eğri (52-78°C)',
        max: 'Tam Patlama (Maksimum)'
      },
      en: {
        auto: 'Automatic (macOS)',
        quiet: 'Quiet (1500 RPM)',
        ai_cool: 'Balanced Curve (52-78°C)',
        max: 'Full Blast (Max)'
      }
    };

    const SENSOR_CAT_EN = {
      'Sistem': 'System',
      'Bellek': 'Memory',
      'Güç': 'Power',
      'Depolama': 'Storage',
      'Disk Sürücüleri': 'Disk Drives'
    };

    function langKey() {
      return cfg && cfg.lang === 'en' ? 'en' : 'tr';
    }

    function t(key, vars) {
      const l = langKey();
      let str = (I18N[l] && I18N[l][key] !== undefined) ? I18N[l][key] : (I18N.tr[key] || key);
      if (vars) {
        for (const [k, v] of Object.entries(vars)) {
          str = str.replace(new RegExp('\\{' + k + '\\}', 'g'), String(v));
        }
      }
      return str;
    }

    function displayPresetName(p) {
      if (!p) return t('repNone');
      const map = BUILTIN_PRESET_NAMES[langKey()];
      if (p.builtin && map && map[p.id]) {
        return map[p.id];
      }
      return p.name;
    }

    function displayCategory(cat) {
      return langKey() === 'en' ? (SENSOR_CAT_EN[cat] || cat) : cat;
    }

    function pressureLevel(raw) {
      const s = String(raw || '').toLowerCase();
      if (s.includes('krit') || s.includes('crit')) return 'crit';
      if (s.includes('uyar') || s.includes('warn')) return 'warn';
      if (s.includes('norm')) return 'norm';
      return 'unknown';
    }

    function pressureText(raw) {
      const lv = pressureLevel(raw);
      if (lv === 'crit') return t('pressureCrit');
      if (lv === 'warn') return t('pressureWarn');
      if (lv === 'norm') return t('pressureNormal');
      return t('pressureUnknown');
    }

    function esc(s) {
      return String(s).replace(/[&<>"']/g, m => ({ '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;' }[m]));
    }

    function applyTheme(mode) {
      const root = document.documentElement;
      if (mode === 'dark' || mode === 'light') root.setAttribute('data-theme', mode);
      else root.removeAttribute('data-theme');
    }

    function changeTheme(mode) {
      localStorage.setItem('exis_theme', mode);
      applyTheme(mode);
    }

    function applyLang() {
      if (!cfg) return;
      document.documentElement.lang = langKey();
      document.querySelectorAll('[data-i18n]').forEach(el => {
        const k = el.getAttribute('data-i18n');
        el.textContent = t(k);
      });
      document.querySelectorAll('[data-i18n-html]').forEach(el => {
        const k = el.getAttribute('data-i18n-html');
        el.innerHTML = t(k);
      });
      document.querySelectorAll('[data-i18n-placeholder]').forEach(el => {
        const k = el.getAttribute('data-i18n-placeholder');
        el.setAttribute('placeholder', t(k));
      });
      resetDomMemo();
      renderPresetsUI();
      setText('prefVersionInfo', t('prefVersionNote', { ver: appVersion }));
      if (lastSnap) renderSnapshot(lastSnap);
    }

    function openTab(name) {
      if (activeTab === name) return;
      activeTab = name;
      document.querySelectorAll('.pane').forEach(p => p.classList.remove('active'));
      document.querySelectorAll('.nav-btn').forEach(b => {
        b.classList.remove('active');
        b.setAttribute('aria-selected', 'false');
      });
      const pane = $('pane-' + name);
      if (pane) pane.classList.add('active');
      const btn = document.querySelector(`.nav-btn[data-tab="${name}"]`);
      if (btn) {
        btn.classList.add('active');
        btn.setAttribute('aria-selected', 'true');
      }
      if (lastSnap) renderActiveTab(lastSnap);
    }

    function openPrefTab(name, el) {
      document.querySelectorAll('.subpane').forEach(p => p.classList.remove('active'));
      document.querySelectorAll('.subtab').forEach(b => b.classList.remove('active'));
      document.getElementById('pref-' + name).classList.add('active');
      el.classList.add('active');
    }

    function closeModals() {
      document.querySelectorAll('.modal-backdrop').forEach(m => m.classList.remove('open'));
      if (lastFocusedBeforeModal && typeof lastFocusedBeforeModal.focus === 'function') {
        lastFocusedBeforeModal.focus();
      }
      lastFocusedBeforeModal = null;
    }

    function fmtBytes(bytes) {
      const gb = bytes / (1024 ** 3);
      return gb >= 1 ? gb.toFixed(1) + ' GB' : Math.round(bytes / (1024 ** 2)) + ' MB';
    }

    function fmtTemp(c) {
      if (c === null || c === undefined || !cfg) return '--';
      const val = cfg.use_fahrenheit ? (c * 9 / 5 + 32) : c;
      const unit = cfg.use_fahrenheit ? '°F' : '°C';
      return (cfg.precise_temp ? val.toFixed(1) : Math.round(val)) + unit;
    }

    function thermalBadge(c) {
      if (c === null || c === undefined) return { text: t('tempNa'), cls: 'b-off' };
      if (c < 50) return { text: t('tempCool'), cls: 'b-cool' };
      if (c < 70) return { text: t('tempNormal'), cls: 'b-norm' };
      if (c < 85) return { text: t('tempWarm'), cls: 'b-warm' };
      return { text: t('tempHot'), cls: 'b-hot' };
    }

    function kvProfile() {
      const kv = lastTuning?.kv_cache_type || 'f16';
      if (kv === 'q4_0') return { kv, mult: 1.06, headroom: 0.35 };
      if (kv === 'q8_0') return { kv, mult: 1.10, headroom: 0.35 };
      return { kv, mult: 1.18, headroom: 0.75 };
    }

    function fitBadge(freeGb, needGb) {
      const { headroom } = kvProfile();
      if (freeGb >= needGb + headroom) return `<span class="badge b-cool">${t('fitOk')}</span>`;
      if (freeGb + 2.0 >= needGb) return `<span class="badge b-warm">${t('fitSwap')}</span>`;
      return `<span class="badge b-hot">${t('fitLow')}</span>`;
    }

    function drawChart() {
      const svg = $('ramChart');
      if (!svg || ramHistory.length < 2) return;
      const pts = ramHistory.map((v, i) => {
        const x = (i / (ramHistory.length - 1)) * 300;
        const y = 40 - (Math.min(100, Math.max(0, v)) / 100) * 35;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      }).join(' ');
      if (pts === lastChartPts && chartPoly && chartLine) return;
      lastChartPts = pts;
      if (!chartPoly || !chartLine || !svg.contains(chartPoly)) {
        const ns = 'http://www.w3.org/2000/svg';
        svg.textContent = '';
        chartPoly = document.createElementNS(ns, 'polygon');
        chartPoly.setAttribute('fill', 'rgba(10,132,255,0.16)');
        chartLine = document.createElementNS(ns, 'polyline');
        chartLine.setAttribute('fill', 'none');
        chartLine.setAttribute('stroke', '#0a84ff');
        chartLine.setAttribute('stroke-width', '1.8');
        svg.appendChild(chartPoly);
        svg.appendChild(chartLine);
      }
      chartPoly.setAttribute('points', `0,44 ${pts} 300,44`);
      chartLine.setAttribute('points', pts);
    }

    function renderPresetsUI() {
      const cpAs = document.getElementById('cockpitAutoSwitch');
      if (cpAs) cpAs.textContent = t('badgeReadOnly');
      const cpTg = document.getElementById('cockpitThermalGuard');
      if (cpTg) cpTg.textContent = t('badgeReadOnly');
      const modeBadge = document.getElementById('fanModeBadge');
      if (modeBadge) modeBadge.textContent = t('badgeReadOnly');
    }

    function metricValue(m) {
      return (m && typeof m === 'object' && m.state === 'value') ? m.value : null;
    }

    function fmtMetric(m, formatter) {
      if (!m || typeof m !== 'object') return t('metricUnavailable');
      if (m.state === 'value') return formatter(m.value);
      if (m.state === 'unsupported') return t('metricUnsupported');
      return t('metricUnavailable');
    }

    function fmtFanRpm(f) {
      if (f && typeof f.current_rpm === 'object') {
        return fmtMetric(f.current_rpm, v => `${v} RPM`);
      }
      return (typeof f?.current_rpm === 'number') ? `${f.current_rpm} RPM` : t('metricUnavailable');
    }

    function fmtFanRange(f) {
      const lo = (f && typeof f.min_rpm === 'object') ? fmtMetric(f.min_rpm, v => `${v}`) : (f?.min_rpm ?? t('metricUnavailable'));
      const hi = (f && typeof f.max_rpm === 'object') ? fmtMetric(f.max_rpm, v => `${v}`) : (f?.max_rpm ?? t('metricUnavailable'));
      return `${lo} — ${hi} RPM`;
    }

    function sensorVal(sn) {
      if (sn && typeof sn.temp_c === 'object') return metricValue(sn.temp_c);
      return (typeof sn?.temp_c === 'number') ? sn.temp_c : null;
    }

    function buildDetailedReport(s) {
      const openPorts = s.ports.filter(p => p.open).map(p => `${p.name} (:${p.port}, ${p.latency_ms}ms)`).join(', ') || t('repNone');
      const enginesStr = s.engines.length ? s.engines.map(e => `${e.name} [${e.detail}]`).join(' | ') : t('repNoEngines');
      const loadedStr = s.ollama_loaded.length
        ? s.ollama_loaded.map(m => `${m.name} (RAM: ${fmtBytes(m.size)}, VRAM: ${fmtBytes(m.size_vram)})`).join(', ')
        : t('repNoModels');
      const fanStr = s.fans.length
        ? s.fans.map(f => `${f.name}: ${fmtFanRpm(f)} (${fmtFanRange(f)})`).join(', ')
        : `${t('repFanless')} (${t('metricUnsupported')})`;
      const topStr = s.top_procs.slice(0, 4).map((p, i) => `${i + 1}. ${p.name} (${fmtBytes(p.mem_bytes)})`).join(' · ');
      const tState = thermalBadge(s.cpu_temp_c).text;
      const activePreset = t('badgeReadOnly');

      const mem = metricValue(s.memory_metric);
      const ramLine = mem
        ? `${mem.used_pct.toFixed(1)}% (${fmtBytes(mem.used_bytes)} / ${fmtBytes(mem.total_bytes)}) | ${t('freeLbl')}: ${fmtBytes(mem.available_bytes)} [App ${fmtBytes(mem.app_memory_bytes)} + Wired ${fmtBytes(mem.wired_bytes)} + Comp ${fmtBytes(mem.compressed_bytes)}] | ${t('repPressure')}: ${pressureText(s.mem_pressure)}`
        : `${t('metricUnavailable')} | ${t('repPressure')}: ${pressureText(s.mem_pressure)}`;
      const gpuBudgetStr = fmtMetric(s.gpu_budget_metric, b => `${(b / (1024 ** 3)).toFixed(1)} GB`);
      const gpuUtilStr = fmtMetric(s.gpu_utilization_metric, v => `${Math.round(v)}%`);
      const gpuMemStr = fmtMetric(s.gpu_unified_mem_metric, v => fmtBytes(v));

      const pLv = pressureLevel(s.mem_pressure);
      let advice = t('repAdviceOk');
      if (pLv === 'crit' || (mem && mem.used_pct >= 88)) advice = t('repAdviceRam');
      else if (s.cpu_temp_c && s.cpu_temp_c >= 85) advice = t('repAdviceTemp');

      const envLine = lastTuning
        ? `FlashAttn=${lastTuning.flash_attention ? 1 : 0} | KV=${lastTuning.kv_cache_type} | KeepAlive=${lastTuning.keep_alive} | MaxModels=${lastTuning.max_loaded_models} | Parallel=${lastTuning.num_parallel}`
        : '—';

      return [
        t('repTitle', { ver: appVersion }),
        `${t('repHw')}: ${s.chip_name} (${s.model_id || 'Mac'}) · ${s.os_version}`,
        `${t('repRam')}: ${ramLine}`,
        `${t('repSwapGpu')}: Swap ${fmtBytes(s.used_swap)} / ${fmtBytes(s.total_swap)} | Metal GPU Budget: ${gpuBudgetStr} | CPU: ${Math.round(s.cpu_pct)}%`,
        `GPU Telemetry (${s.gpu_model || 'Apple Silicon GPU'}): Util ${gpuUtilStr} | Unified GPU Mem: ${gpuMemStr}`,
        `${t('repStorage')}: ${t('ssdFreeLbl')} ${fmtBytes(s.ssd_avail)} / ${fmtBytes(s.ssd_total)}`,
        `${t('repTemp')}: CPU ${fmtMetric(s.cpu_temp_metric, fmtTemp)} (${tState}) | GPU ${fmtMetric(s.gpu_temp_metric, fmtTemp)} | SSD ${fmtMetric(s.ssd_temp_metric, fmtTemp)} | ${t('repSensorCnt')}: ${s.sensors.length}`,
        `${t('repCool')}: ${fanStr} | ${t('repProfile')}: ${activePreset}`,
        `${t('repEngines')}: ${enginesStr}`,
        `${t('repLoaded')}: ${loadedStr}`,
        `${t('repInstalled')}: ${t('repInstalledCnt', { n: s.installed_models.length })}`,
        `${t('repPorts')}: ${openPorts}`,
        `${t('repTuning')}: ${envLine}`,
        `${t('repTop')}: ${topStr || '—'}`,
        `${t('repAdvice')}: ${advice}`
      ].join('\n');
    }

    function sensorTempClass(tempC) {
      if (tempC >= 85) return 'num temp-hot';
      if (tempC >= 70) return 'num temp-warm';
      return 'num temp-norm';
    }

    function renderSensorTable(s) {
      setText('sensorCount', `${s.sensors.length} ${t('sensorsUnit')}`);
      setText('colTempUnit', `${t('colValue')} ${cfg?.use_fahrenheit ? '°F' : '°C'}`);
      const tbody = $('sensorBody');
      if (!tbody) return;
      if (s.sensors.length === 0) {
        if (prevSensorLayoutKey !== 'empty|' + langKey()) {
          prevSensorLayoutKey = 'empty|' + langKey();
          sensorValCells = [];
          prevSensorVals = [];
          prevSensorClasses = [];
          tbody.innerHTML = `<tr><td colspan="2" class="u-s12 muted">${t('noSensors')}</td></tr>`;
        }
        return;
      }

      let layoutKey = langKey();
      for (let i = 0; i < s.sensors.length; i++) {
        layoutKey += '|' + s.sensors[i].category + '\x1f' + s.sensors[i].name;
      }
      if (layoutKey !== prevSensorLayoutKey || sensorValCells.length !== s.sensors.length) {
        prevSensorLayoutKey = layoutKey;
        let html = '';
        let lastCat = '';
        for (const sn of s.sensors) {
          if (sn.category !== lastCat) {
            html += `<tr class="cat-row"><td colspan="2">${esc(displayCategory(sn.category))}</td></tr>`;
            lastCat = sn.category;
          }
          const tv = sensorVal(sn);
          const cls = sensorTempClass(tv ?? 0);
          const ico = SENSOR_ICONS[sn.icon] || SENSOR_ICONS.cpu;
          const label = (sn.temp_c && typeof sn.temp_c === 'object') ? fmtMetric(sn.temp_c, fmtTemp) : fmtTemp(tv);
          html += `<tr><td><div class="sensor-name">${ico}<span>${esc(sn.name)}</span></div></td><td class="${cls}">${label}</td></tr>`;
        }
        tbody.innerHTML = html;
        sensorValCells = Array.from(tbody.querySelectorAll('td.num'));
        prevSensorVals = s.sensors.map(sn => (sn.temp_c && typeof sn.temp_c === 'object') ? fmtMetric(sn.temp_c, fmtTemp) : fmtTemp(sensorVal(sn)));
        prevSensorClasses = s.sensors.map(sn => sensorTempClass(sensorVal(sn) ?? 0));
        return;
      }

      for (let i = 0; i < s.sensors.length; i++) {
        const sn = s.sensors[i];
        const cell = sensorValCells[i];
        if (!cell) continue;
        const tv = sensorVal(sn);
        const val = (sn.temp_c && typeof sn.temp_c === 'object') ? fmtMetric(sn.temp_c, fmtTemp) : fmtTemp(tv);
        if (prevSensorVals[i] !== val) {
          prevSensorVals[i] = val;
          cell.textContent = val;
        }
        const cls = sensorTempClass(tv ?? 0);
        if (prevSensorClasses[i] !== cls) {
          prevSensorClasses[i] = cls;
          cell.className = cls;
        }
      }
    }

    function renderCockpitTab(s) {
      const mem = metricValue(s.memory_metric);
      if (mem) {
        setText('ramPct', mem.used_pct.toFixed(1) + '%');
        setText('ramDetail', `${fmtBytes(mem.used_bytes)} / ${fmtBytes(mem.total_bytes)}`);
        setText('ramFreeDetail', `${t('freeLbl')}: ${fmtBytes(mem.available_bytes)}`);
        setText('swapVal', fmtBytes(mem.swap_used_bytes));
      } else if (s.memory_metric) {
        setText('ramPct', fmtMetric(s.memory_metric, () => ''));
        setText('ramDetail', t('metricUnavailable'));
        setText('ramFreeDetail', t('metricUnavailable'));
        setText('swapVal', t('metricUnavailable'));
      } else {
        setText('ramPct', s.ram_pct.toFixed(1) + '%');
        setText('ramDetail', `${fmtBytes(s.used_mem)} / ${fmtBytes(s.total_mem)}`);
        setText('ramFreeDetail', `${t('freeLbl')}: ${fmtBytes(s.avail_mem)}`);
        setText('swapVal', fmtBytes(s.used_swap));
      }

      setText(
        'gpuUtilVal',
        s.gpu_utilization_metric
          ? fmtMetric(s.gpu_utilization_metric, v => `${Math.round(v)}%`)
          : ((typeof s.gpu_utilization_pct === 'number' && Number.isFinite(s.gpu_utilization_pct)) ? `${Math.round(s.gpu_utilization_pct)}%` : t('metricUnavailable'))
      );
      setText(
        'gpuUnifiedMemVal',
        s.gpu_unified_mem_metric
          ? fmtMetric(s.gpu_unified_mem_metric, v => fmtBytes(v))
          : ((typeof s.gpu_unified_mem_bytes === 'number' && Number.isFinite(s.gpu_unified_mem_bytes)) ? fmtBytes(s.gpu_unified_mem_bytes) : t('metricUnavailable'))
      );
      setText(
        'gpuUpdatedVal',
        (typeof s.gpu_updated_at_epoch === 'number')
          ? new Date(s.gpu_updated_at_epoch * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })
          : t('metricUnavailable')
      );
      setText(
        'gpuVal',
        s.gpu_budget_metric
          ? fmtMetric(s.gpu_budget_metric, b => `${(b / (1024 ** 3)).toFixed(1)} GB`)
          : ((typeof s.gpu_limit_gb === 'number') ? `${s.gpu_limit_gb.toFixed(1)} GB` : t('metricUnavailable'))
      );
      setText('cpuVal', Math.round(s.cpu_pct) + '%');
      setText('ssdMini', `${t('ssdFreeLbl')}: ${fmtBytes(s.ssd_avail)} / ${fmtBytes(s.ssd_total)}`);

      const pLv = pressureLevel(s.mem_pressure);
      const pb = $('pressureBadge');
      if (pb) {
        setText('pressureBadge', pressureText(s.mem_pressure));
        const pbCls = 'badge ' + (pLv === 'crit' ? 'b-hot' : pLv === 'warn' ? 'b-warm' : pLv === 'norm' ? 'b-cool' : 'b-norm');
        if (pb.className !== pbCls) pb.className = pbCls;
      }

      drawChart();

      setText('bigTemp', s.cpu_temp_metric ? fmtMetric(s.cpu_temp_metric, fmtTemp) : fmtTemp(s.cpu_temp_c));
      const tb = thermalBadge(s.cpu_temp_c);
      const tsEl = $('tempState');
      if (tsEl) {
        setText('tempState', tb.text);
        const tsCls = 'temp-state ' + tb.cls;
        if (tsEl.className !== tsCls) tsEl.className = tsCls;
      }
      setText('gpuTempMini', `GPU: ${s.gpu_temp_metric ? fmtMetric(s.gpu_temp_metric, fmtTemp) : fmtTemp(s.gpu_temp_c)}`);

      if (s.fans.length > 0) {
        const f = s.fans[0];
        setText('fanName', f.name);
        setText('fanRpm', fmtFanRpm(f));
        setText('fanRange', fmtFanRange(f));
      } else {
        setText('fanName', t('fanlessShort'));
        setText('fanModeBadge', t('fanlessBadge'));
        setText('fanRpm', t('metricUnsupported'));
        setText('fanRange', t('fanlessBadge'));
      }

      const unloadBtn = $('unloadBtn');
      if (unloadBtn) unloadBtn.disabled = s.ollama_loaded.length === 0;
      const cleanTotal = s.cleanable_apps.reduce((a, b) => a + b.mem_bytes, 0) + s.ollama_loaded.reduce((a, b) => a + b.size, 0);
      const cleanBtn = $('cleanMemBtn');
      if (cleanBtn) cleanBtn.disabled = s.cleanable_apps.length === 0 && s.ollama_loaded.length === 0;
      setText(
        'cleanMemBtn',
        cleanTotal > 0 ? `${t('btnCleanMem')} (~${fmtBytes(cleanTotal)})` : t('btnCleanMem')
      );

      setHtml(
        'enginesList',
        s.engines.length
          ? s.engines.map(e => `<div class="row"><strong>${esc(e.name)}</strong><span class="badge ${e.active_workload ? 'b-cool' : 'b-norm'}">${esc(e.detail)}</span></div>`).join('')
          : `<div class="muted">${t('noEngines')}</div>`
      );

      setText('cleanPreviewNote', cfg?.hide_system_procs ? t('sysHidden') : t('sysAll'));
      setHtml(
        'topAppsList',
        s.top_procs.map((p, i) => `
        <div class="row">
          <span>${i + 1}. ${esc(p.name)}</span>
          <div class="u-s50">
            <strong>${fmtBytes(p.mem_bytes)}</strong>
            ${p.can_close ? `<button class="btn btn-sm" data-action="close-app" data-arg="${esc(p.name)}">${t('btnQuit')}</button>` : ''}
          </div>
        </div>`).join('')
      );

      renderSensorTable(s);
    }

    function fmtErr(e) {
      if (e && typeof e === 'object') {
        if (e.code && e.message) return `[${e.code}] ${e.message}`;
        if (e.message) return String(e.message);
      }
      return String(e || 'Error');
    }

    function formatLegacyAuditLine(audit) {
      if (!audit || !audit.present) return '';
      const owner = audit.owner_uid !== null && audit.owner_uid !== undefined
        ? `uid:${audit.owner_uid} gid:${audit.group_gid ?? '?'}`
        : '?';
      const mode = audit.mode_octal || '?';
      const kind = audit.is_symlink ? t('auditSymlinkYes') : t('auditSymlinkNo');
      return `${t('auditPathLbl')}: ${audit.path} · ${t('auditOwnerLbl')}: ${owner} · ${t('auditModeLbl')}: ${mode} · ${kind}`;
    }

    function renderFanTab(s) {
      const hasFans = s.fans.length > 0;
      const fanlessEl = $('fanlessBanner');
      if (fanlessEl) fanlessEl.style.display = hasFans ? 'none' : 'flex';
      const helperEl = $('fanHelperBanner');
      if (helperEl) helperEl.style.display = hasFans ? 'flex' : 'none';

      const audit = s.legacy_fan_helper;
      const legacyFanEl = $('fanLegacyBanner');
      if (legacyFanEl) legacyFanEl.style.display = (audit && audit.present) ? 'flex' : 'none';
      setText('fanLegacyAuditMeta', formatLegacyAuditLine(audit));
      const restoreFanBtn = $('btnRestoreLegacyAutoFan');
      if (restoreFanBtn) restoreFanBtn.disabled = !(audit && audit.can_restore_auto);

      const sb = $('fanSafetyBanner');
      if (sb) sb.style.display = 'none';

      if (s.fans.length > 0) {
        const f = s.fans[0];
        setText('fanEditorRange', `${fmtFanRpm(f)} (${fmtFanRange(f)})`);
      } else {
        setText('fanEditorRange', `${t('fanlessBadge')} · ${t('metricUnsupported')}`);
      }
    }

    let unifiedInventory = null;
    let pendingModelDelete = null;

    async function refreshUnifiedModels() {
      const box = $('unifiedModelsList');
      try {
        unifiedInventory = await invoke('get_unified_models');
        renderUnifiedModels();
      } catch (e) {
        if (box) box.textContent = String(e);
      }
    }

    function renderUnifiedModels() {
      const badge = $('unifiedDiskBadge');
      const list = $('unifiedModelsList');
      const inspector = $('modelPathInspector');
      if (!unifiedInventory || !list) return;
      if (badge) {
        setText('unifiedDiskBadge', `${unifiedInventory.models.length} · ${fmtBytes(unifiedInventory.unique_disk_bytes)}`);
      }
      if (!unifiedInventory.models.length) {
        setHtml('unifiedModelsList', `<div class="muted">${t('modelNoUnified')}</div>`);
        if (inspector) setHtml('modelPathInspector', `<div class="muted">${t('modelPathEmpty')}</div>`);
        return;
      }
      setHtml(
        'unifiedModelsList',
        unifiedInventory.models.map((m, idx) => {
          const stBadge = m.state === 'loaded'
            ? `<span class="badge b-cool">${t('modelStateLoaded')}</span>`
            : `<span class="badge b-norm">${t('modelStateDisk')}</span>`;
          const quant = m.quantization ? ` · ${esc(m.quantization)}` : '';
          const sharedNote = m.shared_size_bytes > 0 ? ` · ${fmtBytes(m.net_reclaimable_bytes)} net` : '';
          return `<div class="row">
            <div>
              <strong>${esc(m.name)}</strong>
              <div class="muted">${esc(m.provider_label || m.provider)} · ${fmtBytes(m.total_size_bytes)}${sharedNote}${quant}</div>
            </div>
            <div class="row-actions">
              ${stBadge}
              <button class="btn btn-sm" data-action="inspect-model" data-arg="${idx}">${t('btnInspectPath')}</button>
              ${m.can_delete ? `<button class="btn btn-sm" data-action="plan-safe-del" data-arg="${idx}">${t('btnSafeDelete')}</button>` : ''}
              ${m.can_delete ? `<button class="btn btn-sm danger" data-action="plan-clean-del" data-arg="${idx}">${t('btnCleanDelete')}</button>` : ''}
            </div>
          </div>`;
        }).join('')
      );
      if (inspector && !inspector.innerHTML.trim()) {
        setHtml('modelPathInspector', `<div class="muted">${t('modelPathEmpty')}</div>`);
      }
    }

    function inspectUnifiedModel(idx) {
      const m = unifiedInventory?.models?.[Number(idx)];
      const inspector = $('modelPathInspector');
      if (!m || !inspector) return;
      const ppath = m.primary_path || '';
      const linkRow = m.symlink_target
        ? `<div><code class="path">${esc(ppath)} → ${esc(m.symlink_target)}</code></div>`
        : (ppath ? `<div><code class="path">${esc(ppath)}</code></div>` : '');
      const filesHtml = (m.files || []).slice(0, 6).map(f => {
        const line = f.is_symlink && f.symlink_target ? `${f.path} → ${f.symlink_target}` : f.path;
        return `<div class="muted"><code class="path">${esc(line)}</code> (${fmtBytes(f.size_bytes)})</div>`;
      }).join('');
      inspector.innerHTML = `
        <div class="row">
          <strong>${esc(m.name)}</strong>
          <div class="row-actions">
            ${ppath ? `<button class="btn btn-sm" data-action="reveal-path" data-arg="${esc(ppath)}">${t('btnRevealFinder')}</button>` : ''}
            ${ppath ? `<button class="btn btn-sm" data-action="copy-path" data-arg="${esc(ppath)}">${t('btnCopyPath')}</button>` : ''}
          </div>
        </div>
        ${linkRow}
        ${filesHtml}`;
    }

    async function openModelDeleteModal(idx, mode) {
      const m = unifiedInventory?.models?.[Number(idx)];
      if (!m) return;
      try {
        const plan = await invoke('plan_model_delete', {
          provider: m.provider,
          modelId: m.id,
          mode
        });
        pendingModelDelete = { provider: m.provider, modelId: m.id, mode, plan };
        setText('modelDeleteDesc', `${m.name} (${m.provider_label || m.provider}) · ${t('modelNetReclaim')}: ${fmtBytes(plan.net_reclaimable_bytes)}`);
        const delList = (plan.files_to_remove || []).slice(0, 8).map(f => `<div><code class="path">${esc(f.path)}</code> (${fmtBytes(f.size_bytes)})</div>`).join('');
        const sharedList = (plan.shared_files_preserved || []).length
          ? `<div class="u-s10"><strong>${t('modelSharedProtected', { n: plan.shared_files_preserved.length })}</strong>` +
            plan.shared_files_preserved.slice(0, 6).map(s => `<div class="muted"><code class="path">${esc(s.path)}</code> (${esc((s.referenced_by || []).join(', '))})</div>`).join('') +
            `</div>`
          : '';
        const box = $('modelDeletePlanBox');
        if (box) box.innerHTML = delList + sharedList;
        const secWrap = $('modelDeleteSecondWrap');
        const secChk = $('modelDeleteSecondChk');
        if (secChk) secChk.checked = false;
        if (secWrap) secWrap.style.display = mode === 'clean_complete' ? 'flex' : 'none';
        $('modelDeleteModal')?.classList.add('open');
      } catch (e) {
        console.error(e);
      }
    }

    async function confirmModelDelete() {
      if (!pendingModelDelete) return;
      const { provider, modelId, mode } = pendingModelDelete;
      const secondConfirm = Boolean($('modelDeleteSecondChk')?.checked);
      if (mode === 'clean_complete' && !secondConfirm) return;
      closeModals();
      try {
        await invoke('apply_model_delete', {
          provider,
          modelId,
          mode,
          confirmed: true,
          secondConfirm
        });
        pendingModelDelete = null;
        await refreshUnifiedModels();
        await refreshAll(true);
      } catch (e) {
        console.error(e);
      }
    }

    function renderModelsTab(s) {
      if (!unifiedInventory) refreshUnifiedModels();
      const loadedBytes = s.ollama_loaded.reduce((a, b) => a + b.size, 0);
      const mem = metricValue(s.memory_metric);
      const availBytes = mem ? mem.available_bytes : s.avail_mem;
      const freeGb = (availBytes + loadedBytes) / (1024 ** 3);
      const kvp = kvProfile();
      const effEl = $('effFreeBadge');
      if (effEl) {
        setText('effFreeBadge', `${t('availLbl')}: ${freeGb.toFixed(1)} GB (${kvp.kv})`);
        const tip = t('fitTooltip', { kv: kvp.kv, mult: kvp.mult.toFixed(2) });
        if (effEl.title !== tip) effEl.title = tip;
      }

      const tiers = [['3B–4B (Q4 ~2.8 GB)', 2.8], ['7B–8B (Q4 ~5.5 GB)', 5.5], ['12B–14B (Q4 ~9.0 GB)', 9.0], ['24B–32B (Q4 ~19 GB)', 19.0]];
      setHtml('tierList', tiers.map(([l, r]) => `<div class="row"><span>${l}</span>${fitBadge(freeGb, r)}</div>`).join(''));
      const catalog = [
        ['Llama 3.2 3B / Qwen 2.5 3B', '2.2 GB', 2.6],
        ['Phi-4 Mini / Gemma 3 4B', '3.1 GB', 3.6],
        ['DeepSeek-R1 8B / Llama 3.1 8B', '4.9 GB', 5.8],
        ['Qwen 2.5 Coder 7B', '4.7 GB', 5.5],
        ['Gemma 3/4 12B / Qwen 14B', '8.2 GB', 9.0],
        ['Mistral Small 24B / Qwen 32B', '17.5 GB', 19.5]
      ];
      setHtml(
        'catalogList',
        catalog.map(([name, sz, need]) =>
          `<div class="row"><div><strong>${name}</strong> <span class="muted">(${sz})</span></div>${fitBadge(freeGb, need)}</div>`
        ).join('')
      );
      setHtml(
        'installedList',
        s.installed_models.length
          ? s.installed_models.map(m => {
              const needGb = (m.size / (1024 ** 3)) * kvp.mult;
              return `<div class="row"><div><strong>${esc(m.name)}</strong> <span class="muted">(${fmtBytes(m.size)})</span></div><div class="row-actions">${fitBadge(freeGb, needGb)}<button class="btn btn-sm" data-action="copy-ollama" data-arg="${esc(m.name)}">${t('btnCmd')}</button></div></div>`;
            }).join('')
          : `<div class="muted">${t('noInstalledModels')}</div>`
      );
    }

    function renderDebugTab(s) {
      setHtml(
        'portList',
        s.ports.map(p =>
          `<div class="row"><span><strong>${esc(p.name)}</strong> <span class="muted">(:${p.port})</span></span><span class="badge ${p.open ? 'b-cool' : 'b-off'}">${p.open ? t('portOpen', { ms: p.latency_ms }) : t('portClosed')}</span></div>`
        ).join('')
      );
      lastReport = buildDetailedReport(s);
      setText('debugReport', lastReport);
      const pLv = pressureLevel(s.mem_pressure);
      const rh = $('reportHealth');
      if (rh) {
        if (pLv === 'crit' || (s.cpu_temp_c && s.cpu_temp_c >= 85)) {
          setText('reportHealth', t('healthCrit'));
          if (rh.className !== 'badge b-hot') rh.className = 'badge b-hot';
        } else if (pLv === 'warn' || (s.cpu_temp_c && s.cpu_temp_c >= 70)) {
          setText('reportHealth', t('healthWarn'));
          if (rh.className !== 'badge b-warm') rh.className = 'badge b-warm';
        } else {
          setText('reportHealth', t('healthOk'));
          if (rh.className !== 'badge b-cool') rh.className = 'badge b-cool';
        }
      }
    }

    function renderPrefsTab(s) {
      const autoStart = $('pAutoStart');
      if (autoStart && autoStart.checked !== s.launch_at_login) {
        autoStart.checked = s.launch_at_login;
      }
    }

    function renderActiveTab(s) {
      if (activeTab === 'cockpit') renderCockpitTab(s);
      else if (activeTab === 'fan') renderFanTab(s);
      else if (activeTab === 'models') renderModelsTab(s);
      else if (activeTab === 'debug') renderDebugTab(s);
      else if (activeTab === 'prefs') renderPrefsTab(s);
    }

    function renderSnapshot(s) {
      lastSnap = s;
      const memGb = Math.round(s.total_mem / (1024 ** 3));
      setText('chipPill', `${s.chip_name} · ${memGb} GB`);

      const audit = s.legacy_fan_helper;
      const legacyBanner = $('legacyHelperStartupBanner');
      if (legacyBanner) {
        legacyBanner.style.display = (audit && audit.present) ? 'flex' : 'none';
      }
      setText('legacyHelperAuditMeta', formatLegacyAuditLine(audit));
      const restoreGlobalBtn = $('btnRestoreLegacyAutoGlobal');
      if (restoreGlobalBtn) restoreGlobalBtn.disabled = !(audit && audit.can_restore_auto);

      ramHistory.push(s.ram_pct);
      if (ramHistory.length > 35) ramHistory.shift();

      renderActiveTab(s);
      setText('liveStatus', `${t('liveLbl')} · ${cfg?.refresh_secs || 3}s · ${new Date().toLocaleTimeString()}`);
    }

    // ---- HIG CONFIRMATION FLOWS ----
    function openCleanModal() {
      if (!lastSnap) return;
      lastFocusedBeforeModal = document.activeElement;
      const box = document.getElementById('cleanModalList');
      if (lastSnap.cleanable_apps.length === 0) {
        box.innerHTML = `<div class="muted">${t('cleanNone')}</div>`;
      } else {
        box.innerHTML = lastSnap.cleanable_apps.map(a => `
          <label class="u-s51 row">
            <span class="u-s50">
              <input type="checkbox" class="clean-app-chk" value="${esc(a.name)}" />
              <strong>${esc(a.name)}</strong>
            </span>
            <span class="muted">${fmtBytes(a.mem_bytes)}</span>
          </label>`).join('');
      }
      document.getElementById('cleanUnloadModels').checked = false;
      document.getElementById('cleanModal').classList.add('open');
    }

    async function confirmCleanMemory() {
      const apps = Array.from(document.querySelectorAll('.clean-app-chk:checked')).map(el => el.value);
      const unloadModels = document.getElementById('cleanUnloadModels').checked;
      closeModals();
      if (apps.length === 0 && !unloadModels) return;

      const fb = document.getElementById('cleanFeedback');
      fb.textContent = t('cleanRunning');
      try {
        const res = await invoke('clean_memory', { apps, unloadModels });
        const parts = [];
        if (res.closed_apps.length) parts.push(t('cleanClosedApps', { n: res.closed_apps.length, list: res.closed_apps.join(', ') }));
        if (res.unloaded_models) parts.push(t('cleanUnloaded', { n: res.unloaded_models }));
        if (res.reclaimed_bytes > 0) parts.push(t('cleanReclaimed', { size: fmtBytes(res.reclaimed_bytes) }));
        fb.textContent = parts.length ? parts.join(' · ') : t('cleanNothingLeft');
        await refreshAll();
      } catch (e) {
        console.error(e);
        fb.textContent = String(e);
      }
      setTimeout(() => fb.textContent = '', 5000);
    }

    function openRemoveHelperModal() {
      const audit = lastSnap?.legacy_fan_helper;
      if (!audit || !audit.present) return;
      lastFocusedBeforeModal = document.activeElement;
      const box = document.getElementById('removeHelperDetails');
      if (box) {
        const owner = audit.owner_uid !== null && audit.owner_uid !== undefined
          ? `uid:${audit.owner_uid} / gid:${audit.group_gid ?? '?'}`
          : '?';
        const kind = audit.is_symlink ? t('auditSymlinkYes') : t('auditSymlinkNo');
        box.innerHTML = `
          <div><strong>${esc(t('auditPathLbl'))}:</strong> <code class="path">${esc(audit.path)}</code></div>
          <div><strong>${esc(t('auditOwnerLbl'))}:</strong> <code>${esc(owner)}</code> · <strong>${esc(t('auditModeLbl'))}:</strong> <code>${esc(audit.mode_octal || '?')}</code></div>
          <div>${esc(kind)}</div>`;
      }
      document.getElementById('removeHelperModal')?.classList.add('open');
    }

    async function restoreLegacyFanAuto() {
      try {
        await invoke('restore_legacy_fan_auto');
        showFanMsg(t('msgAutoRestored'));
      } catch (e) {
        showFanMsg(fmtErr(e));
      }
      await refreshAll(true);
    }

    async function confirmRemoveLegacyHelper() {
      closeModals();
      showFanMsg(t('msgWaitAdmin'));
      try {
        await invoke('uninstall_fan_helper', { confirmed: true });
        showFanMsg(t('msgHelperRemoved'));
      } catch (e) {
        showFanMsg(fmtErr(e));
      }
      await refreshAll(true);
    }

    // ---- ACTIONS ----
    let refreshInFlight = false;
    async function refreshAll(force = false) {
      if (refreshInFlight) return;
      refreshInFlight = true;
      try { renderSnapshot(await invoke('get_snapshot', { force: Boolean(force) })); }
      catch (e) { console.error(e); }
      finally { refreshInFlight = false; }
    }
    function restartTimer() {
      if (timer) clearInterval(timer);
      timer = setInterval(() => {
        if (!document.hidden) refreshAll(false);
      }, Math.max(2, cfg?.refresh_secs || 3) * 1000);
    }
    document.addEventListener('visibilitychange', () => {
      if (!document.hidden) refreshAll(false);
    });
    async function closeOneApp(name) {
      try { await invoke('quit_single_app', { appName: name }); await refreshAll(true); }
      catch (e) { console.error(e); }
    }
    async function unloadOllama() {
      try { await invoke('unload_ollama'); await refreshAll(true); }
      catch (e) { console.error(e); }
    }

    // ---- FAN RECOVERY & CONFIG PERSISTENCE ----
    function disableFanHelper() {
      openRemoveHelperModal();
    }
    async function persistConfig(nextCfg) {
      try {
        await invoke('save_config', { newCfg: nextCfg });
        return true;
      } catch (err) {
        showFanMsg(`${t('msgSaveErr')}: ${fmtErr(err)}`);
        cfg = await invoke('get_config').catch(() => cfg);
        renderPresetsUI();
        return false;
      }
    }
    let fanMsgTimer = null;
    function showFanMsg(text) {
      const el = document.getElementById('fanMsg');
      if (!el) return;
      if (fanMsgTimer) clearTimeout(fanMsgTimer);
      el.textContent = text;
      if (text) fanMsgTimer = setTimeout(() => { el.textContent = ''; }, 4500);
    }

    // ---- PREFS & TUNING ----
    async function loadPrefs() {
      const savedTheme = localStorage.getItem('exis_theme') || localStorage.getItem('lag_theme') || 'system';
      applyTheme(savedTheme);
      document.getElementById('pTheme').value = savedTheme;

      try { cfg = await invoke('get_config'); } catch (e) { console.error(e); return; }
      document.getElementById('pDock').checked = cfg.show_dock_icon;
      document.getElementById('pHideSys').checked = cfg.hide_system_procs;
      document.getElementById('pRefresh').value = String(cfg.refresh_secs);
      document.getElementById('pSwap').value = String(cfg.swap_alert_gb);
      document.getElementById('pLang').value = cfg.lang;
      document.getElementById('pFahr').checked = cfg.use_fahrenheit;
      document.getElementById('pPrecise').checked = cfg.precise_temp;
      document.getElementById('pBarRam').checked = cfg.bar_show_ram;
      document.getElementById('pBarTemp').checked = cfg.bar_show_temp;
      document.getElementById('pBarFan').checked = cfg.bar_show_fan;
      document.getElementById('pBarAi').checked = cfg.bar_show_ai;
      applyLang();
      restartTimer();
    }
    async function persistPrefs() {
      cfg.lang = document.getElementById('pLang').value;
      cfg.refresh_secs = Number(document.getElementById('pRefresh').value);
      cfg.swap_alert_gb = Number(document.getElementById('pSwap').value);
      cfg.hide_system_procs = document.getElementById('pHideSys').checked;
      cfg.use_fahrenheit = document.getElementById('pFahr').checked;
      cfg.precise_temp = document.getElementById('pPrecise').checked;
      cfg.show_dock_icon = document.getElementById('pDock').checked;
      cfg.bar_show_ram = document.getElementById('pBarRam').checked;
      cfg.bar_show_temp = document.getElementById('pBarTemp').checked;
      cfg.bar_show_fan = document.getElementById('pBarFan').checked;
      cfg.bar_show_ai = document.getElementById('pBarAi').checked;
      if (!(await persistConfig(cfg))) return;
      applyLang();
      restartTimer();
      refreshAll();
    }
    async function toggleAutoStart(val) {
      try { await invoke('set_launch_at_login', { enable: val }); }
      catch (e) { console.error(e); }
    }
    function applyTuningToUI(tCfg) {
      lastTuning = tCfg;
      document.getElementById('flashAttn').checked = tCfg.flash_attention;
      document.getElementById('kvCache').value = tCfg.kv_cache_type;
      document.getElementById('keepAlive').value = tCfg.keep_alive;
      document.getElementById('maxModels').value = tCfg.max_loaded_models;
      document.getElementById('numParallel').value = tCfg.num_parallel;
      const restoreBtn = document.getElementById('btnRestoreOllamaPlist');
      if (restoreBtn) restoreBtn.disabled = !tCfg.has_plist_backup;
      renderEnvVerify(tCfg);
    }
    async function loadTuning() {
      try {
        const tCfg = await invoke('get_ollama_tuning');
        applyTuningToUI(tCfg);
      } catch (e) { console.error(e); }
    }
    function renderEnvVerify(tCfg) {
      document.getElementById('envVerify').textContent = [
        `OLLAMA_FLASH_ATTENTION   = ${tCfg.flash_attention ? '1' : '0'}`,
        `OLLAMA_KV_CACHE_TYPE     = ${tCfg.kv_cache_type}`,
        `OLLAMA_KEEP_ALIVE        = ${tCfg.keep_alive}`,
        `OLLAMA_MAX_LOADED_MODELS = ${tCfg.max_loaded_models}`,
        `OLLAMA_NUM_PARALLEL      = ${tCfg.num_parallel}`
      ].join('\n');
    }
    async function saveTuning(restart) {
      try {
        const tCfg = await invoke('set_ollama_tuning', {
          tuning: {
            flash_attention: document.getElementById('flashAttn').checked,
            kv_cache_type: document.getElementById('kvCache').value,
            keep_alive: document.getElementById('keepAlive').value,
            max_loaded_models: document.getElementById('maxModels').value,
            num_parallel: document.getElementById('numParallel').value
          },
          restartOllama: restart
        });
        applyTuningToUI(tCfg);
        if (lastSnap) renderSnapshot(lastSnap);
        document.getElementById('tuningMsg').textContent = restart ? t('msgSavedRestarted') : t('msgSavedOnly');
      } catch (e) {
        console.error(e);
        document.getElementById('tuningMsg').textContent = String(e);
      }
      setTimeout(() => document.getElementById('tuningMsg').textContent = '', 3500);
    }
    async function restoreOllamaBackup() {
      try {
        const tCfg = await invoke('restore_ollama_plist_backup', { restartOllama: true });
        applyTuningToUI(tCfg);
        if (lastSnap) renderSnapshot(lastSnap);
        document.getElementById('tuningMsg').textContent = t('msgRestoredPlist');
      } catch (e) {
        console.error(e);
        document.getElementById('tuningMsg').textContent = String(e);
      }
      setTimeout(() => document.getElementById('tuningMsg').textContent = '', 3500);
    }
    async function ctrlOllama(action) {
      try { await invoke('control_ollama', { action }); } catch (e) { console.error(e); }
      setTimeout(refreshAll, 1200);
    }
    async function copyFullReport() {
      try {
        if (lastSnap) lastReport = buildDetailedReport(lastSnap);
        await invoke('copy_text', { text: lastReport });
        document.getElementById('copyMsg').textContent = t('msgCopiedReport');
      } catch (e) {
        console.error(e);
        document.getElementById('copyMsg').textContent = String(e);
      }
      setTimeout(() => document.getElementById('copyMsg').textContent = '', 2500);
    }
    async function copyCmd(cmd) {
      try { await invoke('copy_text', { text: cmd }); } catch (e) { console.error(e); }
    }

    // ---- NATIVE MACOS KEYBOARD SHORTCUTS ----
    window.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { closeModals(); return; }
      if (!e.metaKey) return;
      const tabs = ['cockpit', 'fan', 'models', 'tuning', 'debug', 'prefs'];
      if (e.key === ',') { e.preventDefault(); openTab('prefs'); }
      else if (e.key.toLowerCase() === 'w') { e.preventDefault(); invoke('hide_window').catch(console.error); }
      else if (e.key.toLowerCase() === 'r') { e.preventDefault(); refreshAll(true); }
      else if (e.key >= '1' && e.key <= '6') { e.preventDefault(); openTab(tabs[Number(e.key) - 1]); }
    });

    listen('open-tab', (e) => openTab(e.payload));
    listen('open-clean-modal', async () => { openTab('cockpit'); await refreshAll(true); openCleanModal(); });
    listen('force-refresh', async () => { await loadPrefs(); await refreshAll(true); });

    (async () => {
      try {
        const v = await invoke('get_app_version');
        if (typeof v === 'string' && v.trim()) appVersion = v.trim();
      } catch (_) {}
      await loadPrefs();
      await loadTuning();
      await refreshAll(true);
    })();

document.addEventListener('click', (e) => {
  const el = e.target.closest('[data-action]');
  if (!el) return;
  const action = el.dataset.action;
  const arg = el.dataset.arg || '';
  if (action === 'close-app') {
    closeOneApp(arg);
  } else if (action === 'copy-ollama') {
    copyCmd('ollama run ' + arg);
  } else if (action === 'inspect-model') {
    inspectUnifiedModel(arg);
  } else if (action === 'reveal-path') {
    invoke('reveal_model_in_finder', { path: arg }).catch(console.error);
  } else if (action === 'copy-path') {
    copyCmd(arg);
  } else if (action === 'plan-safe-del') {
    openModelDeleteModal(arg, 'safe');
  } else if (action === 'plan-clean-del') {
    openModelDeleteModal(arg, 'clean_complete');
  }
});

// === EXIS CSP-STRICT DOM BINDINGS ===
(function initStrictDomBindings() {
  function bindAll() {
    { const el = document.querySelector('[data-ev="ev-1"]'); if (el) el.addEventListener('click', function(event) { openTab('cockpit'); }); }
    { const el = document.querySelector('[data-ev="ev-2"]'); if (el) el.addEventListener('click', function(event) { openTab('fan'); }); }
    { const el = document.querySelector('[data-ev="ev-3"]'); if (el) el.addEventListener('click', function(event) { openTab('models'); }); }
    { const el = document.querySelector('[data-ev="ev-4"]'); if (el) el.addEventListener('click', function(event) { openTab('tuning'); }); }
    { const el = document.querySelector('[data-ev="ev-5"]'); if (el) el.addEventListener('click', function(event) { openTab('debug'); }); }
    { const el = document.querySelector('[data-ev="ev-6"]'); if (el) el.addEventListener('click', function(event) { openTab('prefs'); }); }
    { const el = document.querySelector('[data-ev="ev-7"]'); if (el) el.addEventListener('click', function(event) { unloadOllama(); }); }
    { const el = document.querySelector('[data-ev="ev-8"]'); if (el) el.addEventListener('click', function(event) { openCleanModal(); }); }
    { const el = document.querySelector('[data-ev="ev-31"]'); if (el) el.addEventListener('click', function(event) { disableFanHelper(); }); }
    { const el = document.querySelector('[data-ev="ev-32"]'); if (el) el.addEventListener('click', function(event) { refreshAll(true); }); }
    { const el = document.querySelector('[data-ev="ev-33"]'); if (el) el.addEventListener('click', function(event) { saveTuning(true); }); }
    { const el = document.querySelector('[data-ev="ev-34"]'); if (el) el.addEventListener('click', function(event) { saveTuning(false); }); }
    { const el = document.querySelector('[data-ev="ev-35"]'); if (el) el.addEventListener('click', function(event) { ctrlOllama('start'); }); }
    { const el = document.querySelector('[data-ev="ev-36"]'); if (el) el.addEventListener('click', function(event) { ctrlOllama('restart'); }); }
    { const el = document.querySelector('[data-ev="ev-37"]'); if (el) el.addEventListener('click', function(event) { ctrlOllama('stop'); }); }
    { const el = document.querySelector('[data-ev="ev-38"]'); if (el) el.addEventListener('click', function(event) { refreshAll(true); }); }
    { const el = document.querySelector('[data-ev="ev-39"]'); if (el) el.addEventListener('click', function(event) { invoke('open_activity_monitor').catch(console.error); }); }
    { const el = document.querySelector('[data-ev="ev-40"]'); if (el) el.addEventListener('click', function(event) { copyFullReport(); }); }
    { const el = document.querySelector('[data-ev="ev-41"]'); if (el) el.addEventListener('click', function(event) { openPrefTab('genel', this); }); }
    { const el = document.querySelector('[data-ev="ev-42"]'); if (el) el.addEventListener('click', function(event) { openPrefTab('sensor', this); }); }
    { const el = document.querySelector('[data-ev="ev-43"]'); if (el) el.addEventListener('click', function(event) { openPrefTab('menubar', this); }); }
    { const el = document.querySelector('[data-ev="ev-44"]'); if (el) el.addEventListener('change', function(event) { toggleAutoStart(this.checked); }); }
    { const el = document.querySelector('[data-ev="ev-45"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-46"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-47"]'); if (el) el.addEventListener('change', function(event) { changeTheme(this.value); }); }
    { const el = document.querySelector('[data-ev="ev-48"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-49"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-50"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-51"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-52"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-53"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-54"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-55"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-56"]'); if (el) el.addEventListener('change', function(event) { persistPrefs(); }); }
    { const el = document.querySelector('[data-ev="ev-57"]'); if (el) el.addEventListener('click', function(event) { invoke('hide_window').catch(console.error); }); }
    { const el = document.querySelector('[data-ev="ev-58"]'); if (el) el.addEventListener('click', function(event) { openTab('prefs'); }); }
    { const el = document.querySelector('[data-ev="ev-59"]'); if (el) el.addEventListener('click', function(event) { closeModals(); }); }
    { const el = document.querySelector('[data-ev="ev-60"]'); if (el) el.addEventListener('click', function(event) { confirmCleanMemory(); }); }
    { const el = document.querySelector('[data-ev="ev-61"]'); if (el) el.addEventListener('click', function(event) { closeModals(); }); }
    { const el = document.querySelector('[data-ev="ev-62"]'); if (el) el.addEventListener('click', function(event) { confirmRemoveLegacyHelper(); }); }
    { const el = document.querySelector('[data-ev="ev-66"]'); if (el) el.addEventListener('click', function(event) { openRemoveHelperModal(); }); }
    { const el = document.querySelector('[data-ev="ev-67"]'); if (el) el.addEventListener('click', function(event) { restoreOllamaBackup(); }); }
    { const el = document.querySelector('[data-ev="ev-68"]'); if (el) el.addEventListener('click', function(event) { restoreLegacyFanAuto(); }); }
    { const el = document.querySelector('[data-ev="ev-70"]'); if (el) el.addEventListener('click', function(event) { restoreLegacyFanAuto(); }); }
    { const el = document.querySelector('[data-ev="ev-71"]'); if (el) el.addEventListener('click', function(event) { refreshUnifiedModels(); }); }
    { const el = document.querySelector('[data-ev="ev-72"]'); if (el) el.addEventListener('click', function(event) { closeModals(); }); }
    { const el = document.querySelector('[data-ev="ev-73"]'); if (el) el.addEventListener('click', function(event) { confirmModelDelete(); }); }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bindAll);
  } else {
    bindAll();
  }
})();
