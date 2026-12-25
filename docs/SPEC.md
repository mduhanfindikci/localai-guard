# EXIS Technical Specification (`docs/SPEC.md`)

**Identifier:** `com.mduhanfindikci.exis`  
**Target Platform:** Apple Silicon (`arm64`) Macs running macOS 13.0+ (Ventura through macOS 27+)  
**License & Product Boundary:** Open-source under MIT. Security, accurate RAM/thermal telemetry, unified local model inventory, path inspection, safe deletion, baseline Fit (`Comfortable / Tight / Does Not Fit`) diagnostics, and the Zero-Leftover EXIS Uninstaller are permanently free and open-core — zero accounts, paywalls, or cloud telemetry.

---

## 1. Target Modular Cargo Workspace Architecture (90–95% Rust)

EXIS transitions incrementally (Phase 2 → Phase 5) from the single-crate `app/src-tauri` layout into a clean Rust-first Cargo Workspace where **90–95% of source code is Rust**:

```text
exis/
├─ Cargo.toml                     # Workspace root + shared lints/clippy policy
├─ AGENTS.md                      # Engineering constitution & quality gates
├─ docs/
│  ├─ SPEC.md                     # Architecture, data contracts & acceptance criteria
│  ├─ DESIGN_SYSTEM.md            # Apple HIG, 8 px grid, semantic tokens, anti-slop
│  ├─ ONBOARDING_SPEC.md          # 30-second read-only onboarding & permission hygiene
│  ├─ SECURITY_DAEMON_RFC.md      # Post-Developer ID SMAppService + XPC specification
│  ├─ COMPATIBILITY.md            # Hardware-verified vs unit-tested matrix
│  ├─ PRIVACY.md                  # 100% offline default & KVKK disclosure
│  ├─ TERMS.md                    # Terms of use & hardware risk notice
│  └─ UNINSTALL.md                # Complete EXIS file/location inventory
├─ scripts/
│  ├─ verify.sh                   # cargo fmt + clippy + workspace test gate
│  └─ release-check.sh            # Developer ID / Hardened Runtime / Notarize / Staple gate
├─ crates/
│  ├─ exis-core/                  # 100% pure Rust (OS-independent, high unit-test coverage)
│  ├─ exis-macos/                 # macOS FFI (libc, mach2, objc2, objc2-metal)
│  ├─ exis-providers/             # ModelProvider trait & local AI engine adapters
│  ├─ exis-bench/                 # Reproducible tok/s, TTFT, GPU%, swap & thermal benchmark
│  ├─ exis-ui/                    # Rust WASM UI (Leptos or Dioxus): 30s onboarding + 6 tabs
│  └─ exis-daemon/                # (Post-Developer ID) Rust core for privileged XPC daemon
├─ src-tauri/                     # Thin Tauri v2 shell, menu bar popover, least-privilege capabilities
└─ macos-bridge/                  # ~2–3% thin Swift/C bridge (Post-Developer ID SMAppService + XPC)
```

Remaining 5–10% non-Rust code is strictly limited to static macOS CSS design tokens, `.plist` / `.entitlements` / `tauri.conf.json`, shell verification scripts, and the thin post-Developer ID Swift/C XPC bridge.

---

## 2. Single-Source-of-Truth Data Contracts

### 2.1 `Metric<T>` (Zero Fake `0` Fallbacks)
Every hardware or telemetry reading MUST be represented explicitly:
- `Metric::Value(T)` — verified reading
- `Metric::Unavailable { reason: String }` — hardware exists or query expected, but read failed/timed out
- `Metric::Unsupported` — capability does not exist on this Mac (e.g., fans on fanless MacBook Air)

Unreadable metrics MUST NEVER render as `0`, `0 °C`, or `0 RPM`.

### 2.2 Single Memory Formula (`exis-core::memory` + `exis-macos::vm_stats`)
Every screen (menu bar, Cockpit, Clean Memory delta, Benchmark, Debug) MUST read from one shared `compute_memory()` function backed by `host_statistics64(HOST_VM_INFO64)`:
- `used_bytes = (internal_page_count - purgeable_count + wire_count + compressor_page_count) * page_size`
- `available_bytes = total_bytes.saturating_sub(used_bytes)`
- `used_pct = (used_bytes as f64 / total_bytes as f64) * 100.0`

Target accuracy: within `~0.5 GB` of macOS Activity Monitor ("Memory Used").

### 2.3 GPU Working Set & Model Fit (`exis-core::kv_estimator` + `exis-macos::metal`)
- GPU AI memory budget sourced from Metal `MTLDevice.recommendedMaxWorkingSetSize` (`https://developer.apple.com/documentation/metal/mtldevice/recommendedmaxworkingsetsize`).
- Model memory estimate:
  - `total_bytes ≈ weights_bytes + kv_cache_bytes + runtime_overhead_bytes`
  - `kv_cache_bytes = 2 * num_layers * context_len * num_kv_heads * head_dim * bytes_per_elem * num_parallel`
- Architecture metadata read from Ollama `/api/show`, GGUF binary headers, or Hugging Face `config.json`.
- Classification: `Comfortable` (Rahat) | `Tight` (Zor) | `DoesNotFit` (Sığmaz) with one concrete technical cause and one actionable recommendation.

### 2.4 Universal Model Provider & Safe Deletion (`exis-providers`, `path_guard`, `ref_count`)
- Unified `ModelProvider` trait: `detect`, `list_installed`, `list_loaded`, `inspect_metadata`, `unload`, `plan_delete`, `apply_delete`, `bench`.
- Supported providers: Ollama (API + `~/.ollama/models`), LM Studio (API + `~/.lmstudio/models`), MLX / Hugging Face (`~/.cache/huggingface/hub/models--*` distinguishing `snapshots/` symlinks from real `blobs/`), llama.cpp / Jan / GPT4All / KoboldCpp / user folders (header-verified via GGUF magic bytes or `safetensors` + `config.json`), and read-only local OpenAI-compatible `127.0.0.1` / `localhost` endpoints.
- Deletion safety: allowlisted roots + `canonicalize()` + symlink/traversal (`../`) rejection (`path_guard`), shared blob `ref_count` preservation, default move-to-Trash (or Ollama `/api/delete`), double-confirmed clean delete showing exact paths, preserved shared blobs, and net reclaimable bytes.

### 2.5 Atomic Reversibility (`exis-core::transaction`)
- Every config/plist mutation takes a SHA-256 verified snapshot in a `0700` backup directory first.
- Shows Old → New diff for explicit user approval, writes to temp file + `sync_all()` + atomic `rename()`, runs post-apply health check (auto-rollback on failure), and appends an entry to `journal.jsonl` enabling: **Undo Last**, **Restore Point**, and **Restore All EXIS Changes to Original**.

### 2.6 Privacy & Network Boundary
- **100% offline by default:** All network probes are restricted strictly to `127.0.0.1` / `localhost`.
- Zero analytics, zero remote telemetry, zero crash uploads, zero user prompt/chat inspection.
- Any future optional internet feature MUST default to OFF.

### 2.7 Zero-Leftover Uninstaller (`exis-macos::paths::ExisPaths`)
- Every path created by EXIS is registered in one central `ExisPaths` struct used by both the app and **Preferences → Completely Uninstall EXIS**.
- User AI models and external runtimes (Ollama, LM Studio, HF cache) are explicitly separated and NEVER deleted unless explicitly selected by the user.

---

## 3. Phase Acceptance Criteria (Phase 0 → Phase 7)

- **Phase 0:** Full read-only codebase inventory, language line ratios, line-numbered claim verification, constitution plan.
- **Phase 1 (Stage 0 — Emergency Security):** Legacy `setuid` helper installation and all `set`/`watch` write paths disabled across every layer with structured errors; existing `4750`/`4755`/symlink helper detected on startup and Fan screen with strictly two recovery actions (**Restore Automatic**, **Remove Legacy Helper** with verified path & confirmation); `docs/SECURITY_DAEMON_RFC.md` published.
- **Phase 2 (Stage 1 & 2 — Accuracy & All Apple Silicon):** Cargo Workspace initialized (`exis-core`, `exis-macos`); single `compute_memory()` function used everywhere; `Metric<T>` removes all fake `0` fallbacks; runtime sensor/fan/Metal discovery across M1–M5+ and fanless Macs; honest `docs/COMPATIBILITY.md`.
- **Phase 3 (Stage 3 — Universal Models & Safe Delete):** `exis-providers` + `path_guard` + `ref_count`; unified inventory, real path inspector (`Link -> Target`), net space calculator, safe Trash & clean delete.
- **Phase 4 (Stage 4 — Diagnostics, Speed/Low-Token Optimization & Transactions):** KV/VRAM Fit engine, `exis-bench`, Measure → Recommend → Apply → Re-measure optimization profiles (Ultra Fast, Low Token / Economic, Balanced, Code & Deep Analysis, Quiet & Cool), atomic `transaction` + `journal.jsonl`.
- **Phase 5 (Stage 5 — Competitive Audit, Wireframes & Apple HIG WASM UI):** Competitor comparison matrix, wireframe approval (30s Onboarding, Cockpit, Models), `exis-ui` Rust WASM implementation (90–95% Rust target), 6 fixed tabs (`Kokpit`, `Modeller`, `AI Ayarları`, `Fan`, `Tercihler`, `Debug`), TR/EN, VoiceOver + keyboard.
- **Phase 6 (Stage 6 — Uninstaller, Privacy/Legal & Signing Gate):** `ExisPaths` zero-leftover uninstaller, KVKK/Terms/Licenses bundled inside `.app`, `scripts/release-check.sh` enforcing Developer ID + Hardened Runtime + Notarization + Staple (beta guard when unsigned).
- **Phase 7 (Docs & Community):** Honest `README.md` (EN + TR), Homebrew Cask template, `SECURITY.md`, `CONTRIBUTING.md`, final hardware test checklist.
