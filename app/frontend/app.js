// Thin CSP-strict Tauri DOM bridge for EXIS.
// All view rendering, localization (TR/EN), onboarding, fit diagnosis, sparklines, and formatting
// live in pure Rust (`crates/exis-ui`, `crates/exis-core`, `crates/exis-providers`, `crates/exis-bench`).
(function () {
  'use strict';

  const invoke = window.__TAURI__.core.invoke;
  const listen = window.__TAURI__.event.listen;
  const TABS = ['cockpit', 'models', 'storage', 'tuning', 'system', 'debug'];

  let cfg = null;
  let lastSnap = null;
  let inventory = null;
  let storageOverview = null;
  let appLeftoverPlan = null;
  let selectedLeftoverApp = null;
  let launchAgents = null;
  let pendingTrashPaths = [];
  let activeTab = 'cockpit';
  let showOnboarding = false;
  let selectedModelIdx = null;
  let fitDiagnosis = null;
  let kvCalcClass = '8b';
  let kvCalcPrecision = 'q8_0';
  let selectedProfileIdx = null;
  let selectedBenchModel = null;
  let customPrompt = '';
  let benchRunning = false;
  let benchBefore = null;
  let benchAfter = null;
  let pendingDiff = null;
  let pendingProfileTuning = null;
  let pendingDelete = null;
  let statusMessage = null;
  let refreshTimer = null;
  let lastFocused = null;
  let themeMode = localStorage.getItem('exis_theme') || 'system';
  const openAccordions = new Set();

  const $ = (id) => document.getElementById(id);

  function esc(s) {
    return String(s ?? '').replace(/[&<>"']/g, (c) => ({
      '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
    }[c]));
  }

  function fmtBytes(b) {
    const n = Number(b) || 0;
    if (n >= 1073741824) return `${(n / 1073741824).toFixed(2)} GB`;
    if (n >= 1048576) return `${Math.round(n / 1048576)} MB`;
    if (n >= 1024) return `${Math.round(n / 1024)} KB`;
    return `${n} B`;
  }

  function applyTheme(mode) {
    themeMode = mode;
    localStorage.setItem('exis_theme', mode);
    if (mode === 'light' || mode === 'dark') {
      document.documentElement.setAttribute('data-theme', mode);
    } else {
      document.documentElement.removeAttribute('data-theme');
    }
  }

  function flashStatus(msg) {
    statusMessage = msg;
    renderView(false);
    setTimeout(() => {
      if (statusMessage === msg) {
        statusMessage = null;
        renderView(false);
      }
    }, 5000);
  }

  function closeModals() {
    document.querySelectorAll('.modal-backdrop.open').forEach((m) => m.classList.remove('open'));
    if (lastFocused && typeof lastFocused.focus === 'function') {
      lastFocused.focus();
      lastFocused = null;
    }
  }

  function syncAccordionStateBeforePatch() {
    document.querySelectorAll('details[data-acc]').forEach((d) => {
      const key = d.dataset.acc;
      if (!key) return;
      if (d.open) openAccordions.add(key);
      else openAccordions.delete(key);
    });
  }

  function restoreAccordionStateAfterPatch() {
    document.querySelectorAll('details[data-acc]').forEach((d) => {
      const key = d.dataset.acc;
      if (key && openAccordions.has(key)) {
        d.setAttribute('open', '');
      }
    });
    const appSel = $('appLeftoverSelect');
    if (appSel && selectedLeftoverApp) {
      appSel.value = selectedLeftoverApp;
    }
  }

  async function renderView(forceRefresh = false, loading = false, errorMessage = null) {
    const root = $('exis-root');
    if (!root) return;
    syncAccordionStateBeforePatch();
    const prevScroll = document.querySelector('.content')?.scrollTop || 0;

    try {
      const res = await invoke('render_exis_ui', {
        req: {
          active_tab: activeTab,
          show_onboarding: showOnboarding,
          loading,
          error_message: errorMessage,
          selected_model_idx: selectedModelIdx,
          inventory,
          fit_diagnosis: fitDiagnosis,
          kv_calc_class: kvCalcClass,
          kv_calc_precision: kvCalcPrecision,
          storage: storageOverview,
          app_leftover_plan: appLeftoverPlan,
          launch_agents: launchAgents || [],
          selected_profile_idx: selectedProfileIdx,
          selected_bench_model: selectedBenchModel,
          custom_prompt: customPrompt,
          bench_running: benchRunning,
          bench_before: benchBefore,
          bench_after: benchAfter,
          pending_diff: pendingDiff,
          status_message: statusMessage,
          theme: themeMode,
          force_refresh: forceRefresh
        }
      });
      lastSnap = res.snapshot;
      if (!selectedBenchModel && lastSnap?.installed_models?.length) {
        selectedBenchModel = lastSnap.installed_models[0].name;
      }
      root.setAttribute('aria-busy', loading ? 'true' : 'false');
      root.innerHTML = res.html;
      restoreAccordionStateAfterPatch();
      const contentEl = document.querySelector('.content');
      if (contentEl && prevScroll > 0) contentEl.scrollTop = prevScroll;
    } catch (err) {
      root.setAttribute('aria-busy', 'false');
      root.textContent = String(err);
    }
  }

  async function refreshInventory() {
    try {
      inventory = await invoke('get_unified_models');
    } catch (err) {
      flashStatus(String(err));
    }
    await renderView(false);
  }

  async function refreshStorage() {
    flashStatus('Depolama ve geliştirici önbellekleri taranıyor...');
    try {
      storageOverview = await invoke('scan_storage_overview');
      statusMessage = `Tarama tamamlandı · ${fmtBytes(storageOverview.total_cache_bytes)} önbellek bulundu.`;
    } catch (err) {
      statusMessage = String(err);
    }
    await renderView(false);
  }

  async function refreshLaunchAgents() {
    try {
      launchAgents = await invoke('list_launch_agents');
    } catch (err) {
      flashStatus(String(err));
    }
    await renderView(false);
  }

  function scheduleRefresh() {
    if (refreshTimer) clearInterval(refreshTimer);
    const secs = Math.max(2, Number(cfg?.refresh_secs || 3));
    refreshTimer = setInterval(() => {
      const activeTag = document.activeElement?.tagName;
      const editing = activeTag === 'INPUT' || activeTag === 'SELECT' || activeTag === 'TEXTAREA';
      if (!document.hidden && !editing && !benchRunning && !document.querySelector('.modal-backdrop.open')) {
        renderView(false);
      }
    }, secs * 1000);
  }

  function openCleanModal() {
    if (!lastSnap) return;
    lastFocused = document.activeElement;
    const list = $('cleanModalList');
    if (list) {
      const apps = lastSnap.cleanable_apps || [];
      list.innerHTML = apps.length
        ? apps.map((a) => `<label class="kv-row"><span><input type="checkbox" class="clean-app-chk" value="${esc(a.name)}" /> <strong>${esc(a.name)}</strong></span><span class="muted tabular">${fmtBytes(a.mem_bytes)}</span></label>`).join('')
        : '<div class="muted">Kapatılabilecek arka plan uygulaması bulunamadı.</div>';
    }
    const chk = $('cleanUnloadModels');
    if (chk) chk.checked = false;
    $('cleanModal')?.classList.add('open');
  }

  function openRemoveHelperModal() {
    const audit = lastSnap?.legacy_fan_helper;
    if (!audit || !audit.present) return;
    lastFocused = document.activeElement;
    const box = $('removeHelperDetails');
    if (box) {
      box.innerHTML = `<div><code class="path">${esc(audit.path)}</code></div><div class="muted">uid:${esc(audit.owner_uid)} · mode:${esc(audit.mode_octal)} · ${audit.is_symlink ? 'SYMLINK' : 'dosya'}</div>`;
    }
    $('removeHelperModal')?.classList.add('open');
  }

  function openStorageTrashModal(rawArg) {
    const paths = String(rawArg || '').split('\n').map((s) => s.trim()).filter(Boolean);
    if (!paths.length) return;
    lastFocused = document.activeElement;
    pendingTrashPaths = paths;
    const box = $('storageTrashList');
    if (box) {
      box.innerHTML = paths.map((p) => `<div><code class="path">${esc(p)}</code></div>`).join('');
    }
    $('storageTrashModal')?.classList.add('open');
  }

  async function openModelDeleteModal(idx, mode) {
    const m = inventory?.models?.[Number(idx)];
    if (!m) return;
    lastFocused = document.activeElement;
    try {
      const plan = await invoke('plan_model_delete', { provider: m.provider, modelId: m.id, mode });
      pendingDelete = { provider: m.provider, modelId: m.id, mode };
      const desc = $('modelDeleteDesc');
      if (desc) desc.textContent = `${m.name} (${m.provider_label}) · Açılacak net alan: ${fmtBytes(plan.net_reclaimable_bytes)}`;
      const box = $('modelDeletePlanBox');
      if (box) {
        const rmHtml = (plan.files_to_remove || []).slice(0, 8).map((f) => `<div><code class="path">${esc(f.path)}</code> (${fmtBytes(f.size_bytes)})</div>`).join('');
        const keepHtml = (plan.shared_files_preserved || []).length
          ? `<div class="mt-8"><strong>Korunan ortak dosyalar (${plan.shared_files_preserved.length}):</strong>${plan.shared_files_preserved.slice(0, 6).map((s) => `<div class="muted"><code class="path">${esc(s.path)}</code> (${esc((s.referenced_by || []).join(', '))})</div>`).join('')}</div>`
          : '';
        box.innerHTML = rmHtml + keepHtml;
      }
      const secChk = $('modelDeleteSecondChk');
      const secWrap = $('modelDeleteSecondWrap');
      if (secChk) secChk.checked = false;
      if (secWrap) secWrap.classList.toggle('is-hidden', mode !== 'clean_complete');
      $('modelDeleteModal')?.classList.add('open');
    } catch (err) {
      flashStatus(String(err));
    }
  }

  async function openUninstallModal() {
    lastFocused = document.activeElement;
    try {
      const plan = await invoke('plan_exis_uninstall');
      const box = $('uninstallPlanBox');
      if (box) {
        const own = (plan.exis_owned_paths || []).map((p) => `<div><code class="path">${esc(p.path)}</code> (${p.exists ? fmtBytes(p.size_bytes) : 'yok'})</div>`).join('');
        const prot = (plan.protected_user_ai_paths || []).map((p) => `<div class="muted">Korunur: <code class="path">${esc(p)}</code></div>`).join('');
        box.innerHTML = own + (prot ? `<div class="mt-8">${prot}</div>` : '');
      }
      $('uninstallModal')?.classList.add('open');
    } catch (err) {
      flashStatus(String(err));
    }
  }

  async function handleAction(action, arg) {
    if (action === 'open-tab') {
      const normalized = arg === 'prefs' ? 'system' : arg;
      activeTab = TABS.includes(normalized) ? normalized : 'cockpit';
      if (activeTab === 'models' && !inventory) await refreshInventory();
      else if (activeTab === 'storage' && !storageOverview) await refreshStorage();
      else if (activeTab === 'system' && launchAgents === null) await refreshLaunchAgents();
      else await renderView(false);
    } else if (action === 'finish-onboarding') {
      showOnboarding = false;
      const normalized = arg === 'prefs' ? 'system' : arg;
      activeTab = TABS.includes(normalized) ? normalized : 'cockpit';
      if (cfg && !cfg.onboarding_seen) {
        cfg.onboarding_seen = true;
        await invoke('save_config', { newCfg: cfg }).catch(() => {});
      }
      if (activeTab === 'storage' && !storageOverview) await refreshStorage();
      else await renderView(true);
    } else if (action === 'show-onboarding') {
      showOnboarding = true;
      await renderView(false);
    } else if (action === 'refresh') {
      await renderView(true);
    } else if (action === 'refresh-models') {
      await refreshInventory();
    } else if (action === 'inspect-model') {
      selectedModelIdx = Number(arg);
      openAccordions.add('mod-paths');
      await renderView(false);
    } else if (action === 'open-backups') {
      activeTab = 'system';
      openAccordions.add('sys-backups');
      if (launchAgents === null) await refreshLaunchAgents();
      else await renderView(false);
    } else if (action === 'kv-calc-class') {
      kvCalcClass = arg || '8b';
      openAccordions.add('mod-calc');
      await renderView(false);
    } else if (action === 'kv-calc-prec') {
      kvCalcPrecision = arg || 'q8_0';
      openAccordions.add('mod-calc');
      await renderView(false);
    } else if (action === 'diagnose-model') {
      const m = inventory?.models?.[Number(arg)];
      if (!m) return;
      openAccordions.add('mod-calc');
      const meta = await invoke('inspect_model_metadata', { provider: m.provider, modelId: m.id }).catch(() => null);
      fitDiagnosis = await invoke('diagnose_model_fit', {
        input: {
          model_name: m.name,
          weights_bytes: m.total_size_bytes,
          num_layers: meta?.num_layers || 32,
          num_kv_heads: meta?.num_kv_heads || 8,
          head_dim: meta?.head_dim || 128,
          context_length: Math.min(meta?.context_length || 8192, 16384),
          kv_precision: 'q8_0',
          parallel_requests: 1,
          flash_attention: true,
          quantization: m.quantization || null
        }
      });
      await renderView(false);
    } else if (action === 'plan-safe-delete') {
      await openModelDeleteModal(arg, 'safe');
    } else if (action === 'plan-clean-delete') {
      await openModelDeleteModal(arg, 'clean_complete');
    } else if (action === 'confirm-model-delete') {
      if (!pendingDelete) return;
      const sec = Boolean($('modelDeleteSecondChk')?.checked);
      if (pendingDelete.mode === 'clean_complete' && !sec) return;
      closeModals();
      await invoke('apply_model_delete', {
        provider: pendingDelete.provider,
        modelId: pendingDelete.modelId,
        mode: pendingDelete.mode,
        confirmed: true,
        secondConfirm: sec
      });
      pendingDelete = null;
      await refreshInventory();
    } else if (action === 'reveal-path') {
      await invoke('reveal_model_in_finder', { path: arg }).catch((e) => flashStatus(String(e)));
    } else if (action === 'scan-storage') {
      await refreshStorage();
    } else if (action === 'reveal-storage') {
      await invoke('reveal_storage_path', { path: arg }).catch((e) => flashStatus(String(e)));
    } else if (action === 'plan-trash-paths') {
      openStorageTrashModal(arg);
    } else if (action === 'confirm-storage-trash') {
      const targets = pendingTrashPaths.slice();
      pendingTrashPaths = [];
      closeModals();
      if (!targets.length) return;
      const res = await invoke('trash_storage_paths', { paths: targets, confirmed: true }).catch((e) => {
        flashStatus(String(e));
        return null;
      });
      if (res) {
        const msg = res.trashed_paths.length
          ? `${res.trashed_paths.length} öğe Çöp Kutusu'na taşındı (${fmtBytes(res.reclaimed_bytes)} açıldı).`
          : (res.skipped_paths[0] || 'Taşınacak uygun öğe bulunamadı.');
        storageOverview = await invoke('scan_storage_overview').catch(() => storageOverview);
        if (selectedLeftoverApp) {
          appLeftoverPlan = await invoke('scan_app_leftovers', { appPath: selectedLeftoverApp }).catch(() => null);
        }
        flashStatus(msg);
      }
      await renderView(true);
    } else if (action === 'scan-app-leftovers') {
      const appPath = String($('appLeftoverSelect')?.value || '');
      if (!appPath) return;
      selectedLeftoverApp = appPath;
      openAccordions.add('st-apps');
      appLeftoverPlan = await invoke('scan_app_leftovers', { appPath }).catch((e) => {
        flashStatus(String(e));
        return null;
      });
      await renderView(false);
    } else if (action === 'refresh-launch-agents') {
      await refreshLaunchAgents();
    } else if (action === 'toggle-launch-agent') {
      const sep = arg.indexOf('|');
      if (sep < 0) return;
      const enable = arg.slice(0, sep) === 'enable';
      const plistPath = arg.slice(sep + 1);
      await invoke('toggle_launch_agent', { plistPath, enable, confirmed: true })
        .then((item) => flashStatus(`${item.label} ${enable ? 'etkinleştirildi' : 'devre dışı bırakıldı'}.`))
        .catch((e) => flashStatus(String(e)));
      await refreshLaunchAgents();
    } else if (action === 'copy-text') {
      await invoke('copy_text', { text: arg });
      flashStatus('Panoya kopyalandı.');
    } else if (action === 'copy-report') {
      const pre = document.querySelector('.report-pre');
      if (pre) {
        await invoke('copy_text', { text: pre.textContent || '' });
        flashStatus('Teşhis raporu kopyalandı.');
      }
    } else if (action === 'unload-ollama') {
      const n = await invoke('unload_ollama');
      flashStatus(n > 0 ? `${n} model RAM'den kapatıldı.` : 'Kapatılacak açık model yoktu.');
      await renderView(true);
    } else if (action === 'open-clean-modal') {
      openCleanModal();
    } else if (action === 'confirm-clean') {
      const apps = Array.from(document.querySelectorAll('.clean-app-chk:checked')).map((el) => el.value);
      const unloadModels = Boolean($('cleanUnloadModels')?.checked);
      closeModals();
      if (!apps.length && !unloadModels) return;
      const res = await invoke('clean_memory', { apps, unloadModels });
      flashStatus(`+${fmtBytes(res.reclaimed_bytes)} RAM açıldı.`);
      await renderView(true);
    } else if (action === 'quit-single-app') {
      await invoke('quit_single_app', { appName: arg });
      await renderView(true);
    } else if (action === 'restore-legacy-auto') {
      await invoke('restore_legacy_fan_auto').then(() => flashStatus('Fanlar macOS Otomatik moduna döndürüldü.')).catch((e) => flashStatus(String(e?.message || e)));
      await renderView(true);
    } else if (action === 'open-remove-helper-modal') {
      openRemoveHelperModal();
    } else if (action === 'confirm-remove-helper') {
      closeModals();
      await invoke('uninstall_fan_helper', { confirmed: true }).then(() => flashStatus('Eski fan yardımcısı kaldırıldı.')).catch((e) => flashStatus(String(e?.message || e)));
      await renderView(true);
    } else if (action === 'preview-profile') {
      const idx = Number(arg);
      const profiles = await invoke('list_optimization_profiles');
      const p = profiles[idx];
      if (!p) return;
      selectedProfileIdx = idx;
      pendingProfileTuning = {
        flash_attention: p.flash_attention,
        kv_cache_type: p.kv_cache_type,
        keep_alive: p.keep_alive,
        max_loaded_models: String(p.max_loaded_models),
        num_parallel: String(p.num_parallel),
        has_plist_backup: false
      };
      pendingDiff = await invoke('preview_ollama_transaction', { tuning: pendingProfileTuning });
      await renderView(false);
    } else if (action === 'apply-pending-diff') {
      if (!pendingProfileTuning) return;
      flashStatus('Profil uygulanıyor ve Ollama yenileniyor...');
      await invoke('apply_ollama_transaction', { tuning: pendingProfileTuning, restartOllama: true, confirmed: true })
        .then(() => { pendingDiff = null; pendingProfileTuning = null; selectedProfileIdx = null; flashStatus('Ayarlar SHA-256 yedekli olarak uygulandı.'); })
        .catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'cancel-pending-diff') {
      pendingDiff = null;
      pendingProfileTuning = null;
      selectedProfileIdx = null;
      await renderView(false);
    } else if (action === 'preview-manual-tuning' || action === 'apply-manual-tuning') {
      openAccordions.add('ai-advanced');
      const manualTuning = {
        flash_attention: Boolean($('manualFlashAttn')?.checked),
        kv_cache_type: String($('manualKvCache')?.value || 'f16'),
        keep_alive: String($('manualKeepAlive')?.value || '5m'),
        max_loaded_models: String($('manualMaxModels')?.value || '1'),
        num_parallel: String($('manualNumParallel')?.value || '1'),
        has_plist_backup: false
      };
      selectedProfileIdx = null;
      if (action === 'preview-manual-tuning') {
        pendingProfileTuning = manualTuning;
        pendingDiff = await invoke('preview_ollama_transaction', { tuning: manualTuning });
        await renderView(false);
      } else {
        flashStatus('Manuel Ollama ayarları kaydediliyor...');
        await invoke('apply_ollama_transaction', { tuning: manualTuning, restartOllama: true, confirmed: true })
          .then(() => { pendingDiff = null; pendingProfileTuning = null; flashStatus('Manuel ayarlar uygulandı ve geri alma noktası kaydedildi.'); })
          .catch((e) => flashStatus(String(e)));
        await renderView(true);
      }
    } else if (action === 'ctrl-ollama') {
      flashStatus(`Ollama servisi (${arg})...`);
      await invoke('control_ollama', { action: arg }).catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'prune-tx-history') {
      const n = await invoke('prune_transaction_history').catch((e) => { flashStatus(String(e)); return 0; });
      if (n > 0) flashStatus(`${n} eski arşiv kaydı temizlendi.`);
      await renderView(true);
    } else if (action === 'run-benchmark') {
      const selectEl = $('benchModelSelect');
      const model = (selectEl && selectEl.value) || selectedBenchModel || lastSnap?.installed_models?.[0]?.name;
      if (!model) { flashStatus('Test için kurulu Ollama modeli bulunamadı.'); return; }
      openAccordions.add('ai-bench');
      const promptEl = $('benchCustomPrompt');
      if (promptEl) customPrompt = promptEl.value;
      const promptToSend = customPrompt.trim() || 'Explain unified memory on Apple Silicon in three clear sentences.';
      selectedBenchModel = model;
      benchRunning = true;
      statusMessage = `Hız testi çalışıyor (${model})... Bu işlem 5–20 saniye sürebilir.`;
      await renderView(false);
      const res = await invoke('run_model_benchmark', {
        req: { backend: 'ollama', base_url: 'http://127.0.0.1:11434', model, prompt: promptToSend, num_predict: 96, context_length: 4096, disable_thinking: false, kv_cache_type: null, flash_attention: null }
      }).catch((e) => { flashStatus(String(e)); return null; });
      benchRunning = false;
      if (res) {
        if (!benchBefore) {
          benchBefore = res;
          flashStatus('İlk ölçüm (Önce) tamamlandı! Şimdi bir profil uygulayıp tekrar ölç.');
        } else {
          benchAfter = res;
          flashStatus('İkinci ölçüm (Sonra) tamamlandı — Önce/Sonra farkı aşağıda.');
        }
      }
      await renderView(true);
    } else if (action === 'reset-benchmark') {
      benchBefore = null;
      benchAfter = null;
      flashStatus('Hız testi sonuçları sıfırlandı.');
      await renderView(false);
    } else if (action === 'undo-last-tx') {
      await invoke('undo_last_transaction', { restartOllama: true }).then(() => flashStatus('Son değişiklik geri alındı.')).catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'restore-tx-point') {
      await invoke('restore_transaction_point', { txId: arg, restartOllama: true }).then(() => flashStatus('Seçilen noktaya dönüldü.')).catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'restore-all-tx') {
      await invoke('restore_all_transactions', { restartOllama: true }).then(() => flashStatus('Tüm Ollama ayarları ilk haline döndürüldü.')).catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'toggle-lang') {
      if (!cfg) return;
      cfg.lang = cfg.lang === 'en' ? 'tr' : 'en';
      await invoke('save_config', { newCfg: cfg });
      await renderView(false);
    } else if (action === 'toggle-theme') {
      applyTheme(themeMode === 'system' ? 'dark' : (themeMode === 'dark' ? 'light' : 'system'));
      await renderView(false);
    } else if (action === 'open-uninstall-modal') {
      await openUninstallModal();
    } else if (action === 'confirm-uninstall') {
      const restoreSettings = Boolean($('uninstallRestoreTx')?.checked);
      const removeAppBundle = Boolean($('uninstallRemoveApp')?.checked);
      closeModals();
      await invoke('apply_exis_uninstall', { req: { confirmed: true, restore_exis_settings: restoreSettings, remove_app_bundle: removeAppBundle } })
        .then((r) => flashStatus(`Temizlendi: ${(r.removed_paths || []).length} öğe.`))
        .catch((e) => flashStatus(String(e)));
      await renderView(true);
    } else if (action === 'open-activity-monitor') {
      invoke('open_activity_monitor').catch(() => {});
    } else if (action === 'hide-window') {
      invoke('hide_window').catch(() => {});
    } else if (action === 'close-modals') {
      closeModals();
    }
  }

  document.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-action]');
    if (!btn || btn.disabled) return;
    handleAction(btn.dataset.action, btn.dataset.arg || '').catch((err) => flashStatus(String(err)));
  });

  document.addEventListener('input', (e) => {
    if (e.target && e.target.id === 'benchCustomPrompt') {
      customPrompt = e.target.value;
    }
  });

  document.addEventListener('toggle', (e) => {
    const d = e.target;
    if (d && d.tagName === 'DETAILS' && d.dataset?.acc) {
      if (d.open) openAccordions.add(d.dataset.acc);
      else openAccordions.delete(d.dataset.acc);
    }
  }, true);

  document.addEventListener('change', async (e) => {
    if (e.target.id === 'appLeftoverSelect') {
      selectedLeftoverApp = e.target.value;
      return;
    }
    if (e.target.dataset?.select === 'bench-model') {
      selectedBenchModel = e.target.value;
      return;
    }
    const pref = e.target.dataset?.pref;
    if (!pref || !cfg) return;
    const checked = Boolean(e.target.checked);
    if (pref === 'launch_at_login') {
      await invoke('set_launch_at_login', { enable: checked });
    } else if (pref === 'temp_unit_f') {
      cfg.use_fahrenheit = checked;
      await invoke('save_config', { newCfg: cfg });
    } else if (pref in cfg) {
      cfg[pref] = checked;
      await invoke('save_config', { newCfg: cfg });
    }
    await renderView(true);
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { closeModals(); return; }
    if (!e.metaKey) return;
    if (e.key === ',') { e.preventDefault(); handleAction('open-tab', 'system'); }
    else if (e.key.toLowerCase() === 'w') { e.preventDefault(); invoke('hide_window').catch(() => {}); }
    else if (e.key.toLowerCase() === 'r') { e.preventDefault(); renderView(true); }
    else if (e.key >= '1' && e.key <= '6') { e.preventDefault(); handleAction('open-tab', TABS[Number(e.key) - 1]); }
  });

  listen('open-tab', (e) => handleAction('open-tab', String(e.payload || 'cockpit')));
  listen('open-clean-modal', async () => { activeTab = 'cockpit'; await renderView(true); openCleanModal(); });

  (async function init() {
    applyTheme(themeMode);
    try {
      cfg = await invoke('get_config');
      showOnboarding = !cfg.onboarding_seen;
      await renderView(false, true);
      inventory = await invoke('get_unified_models').catch(() => null);
      await renderView(true, false);
      scheduleRefresh();
    } catch (err) {
      await renderView(false, false, String(err));
    }
  })();
})();
