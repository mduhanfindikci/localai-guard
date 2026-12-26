# EXIS — Local AI & System Cockpit for Apple Silicon

> **3-Second Clarity for Local AI on Mac:** Know your real free unified memory, Metal GPU AI budget, installed local models across every provider, thermal headroom, and exact `tok/s` impact — **100% offline, ~94.5% Rust, zero leftovers**.

**[Türkçe README için tıklayın → `README.tr.md`](README.tr.md)**

---

## Why EXIS?

Running local LLMs on Apple Silicon (Ollama, LM Studio, MLX, Hugging Face, llama.cpp) fails quietly when KV caches spill into swap or duplicate model blobs silently consume tens of gigabytes.

EXIS solves three concrete problems without cloud accounts, telemetry, or Electron bloat:

1. **Single-Source Truth Telemetry:** Unified memory is read directly via macOS Mach `host_statistics64` using Apple Activity Monitor's formula `(Anonymous − Purgeable + Wired + Compressor) × page_size`, paired with Metal `MTLDevice.recommendedMaxWorkingSetSize`. Unreadable hardware sensors are shown honestly as **Unavailable** or **Unsupported** (`Metric<T>`) — never fake `0`.
2. **Universal Model Inventory & Safe Cleanup:** Inspect models across **Ollama**, **LM Studio**, **MLX / Hugging Face Hub**, **llama.cpp / Jan / GPT4All / KoboldCpp**, and local loopback OpenAI-compatible servers. View exact disk paths (`Symlink → Target`), reveal in Finder, and delete via **Safe Mode** (Ollama API / macOS Trash) or double-confirmed **Clean Delete** with `PathGuard` + shared-blob `ref_count` protection.
3. **Measurable Speed & 100% Reversibility:** Diagnose **Comfortable / Tight / Does Not Fit** with exact KV cache math (`2 × layers × ctx × kv_heads × head_dim × bytes × parallel`), benchmark `tok/s`, TTFT, GPU offload %, swap delta, and thermal rise (`exis-bench`), apply 5 built-in speed/low-token profiles via SHA-256 `0700` backups + atomic `rename` + health-check auto-rollback (`journal.jsonl`), and remove EXIS completely with zero leftovers.

---

## Visual Walkthrough (Capture Guide for Maintainers)

Before tagging a signed public release, capture these four real macOS screenshots/GIFs on physical Apple Silicon hardware and place them under `assets/screenshots/`:

1. `assets/screenshots/01-onboarding.png` — 30-second read-only Hardware Mirror (Light & Dark mode, Mac mini M4).
2. `assets/screenshots/02-cockpit.png` — Cockpit 3-Second Clarity view with Activity Monitor open side-by-side confirming `< ~0.5 GB` RAM parity.
3. `assets/screenshots/03-models-delete.png` — Unified Model Inventory with Path Inspector (`Symlink → Target`) and Safe/Clean Delete modal showing protected shared blobs (`ref_count > 1`).
4. `assets/screenshots/04-tuning-bench.png` — AI Settings showing a real Before vs. After benchmark delta (`tok/s`, TTFT, swap) and the `journal.jsonl` rollback controls.

---

## Architecture (94.5% Rust Workspace)

```text
exis/
├─ crates/exis-core/       # Pure Rust: Metric<T>, single RAM formula, KV/VRAM fit, optimizer, PathGuard, ref_count, SHA-256 TransactionEngine
├─ crates/exis-macos/      # Native FFI: host_statistics64, Metal working set, runtime SMC/IOKit discovery, Trash, legacy 4750 audit, ExisPaths, Zero-Leftover Uninstaller
├─ crates/exis-providers/  # ModelProvider trait: Ollama, LM Studio, MLX/HF, GGUF header validator, loopback OpenAI
├─ crates/exis-bench/      # Reproducible tok/s, prompt tok/s, TTFT, GPU offload %, swap delta, thermal delta
├─ crates/exis-ui/         # Pure-Rust Apple HIG view engine (TR/EN, 30s onboarding, 6 fixed tabs, ARIA, zero inline handlers)
└─ app/src-tauri/          # Thin Tauri v2 macOS shell, menu bar tray, strict zero-unsafe CSP
```

---

## 30-Second Local Setup (Source / Beta Build)

**Requirements:** macOS 13.0+ (Apple Silicon), Rust stable toolchain (`rustup`), Xcode Command Line Tools.

```bash
git clone https://github.com/mduhanfindikci/exis.git
cd exis
./scripts/verify.sh          # Runs rustfmt, clippy (-D warnings), and all workspace unit tests
./build-exis.sh              # Builds EXIS.app & DMG (ad-hoc local beta if Developer ID env vars are unset)
```

> **Honest Signing Status:** Public signed/notarized releases require an Apple Developer ID Application certificate (`./scripts/release-check.sh` enforces Developer ID, Hardened Runtime, `notarytool`, and `stapler` and stops as **BETA ONLY** without a certificate). A Homebrew Cask template is provided at [`packaging/homebrew/exis.rb`](packaging/homebrew/exis.rb) for use once notarized releases ship.

---

## Hardware & macOS Compatibility Summary

Full honest matrix: [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)

| Platform / Family | Status | Verification Evidence |
| --- | --- | --- |
| **Apple M4 (Mac mini M4, macOS 26.7.4)** | Physically tested | Live `host_statistics64`, Metal GPU budget, SMC/IOKit sensors, `verify.sh` |
| **Apple M1 / M2 / M3 / M5+ & macOS 13–27+** | Runtime discovery + unit tested | Zero hardcoded chip branches; mock & simulation tests in `exis-core` — physical Mac checks pending |
| **Fanless MacBook Air (M1–M4+)** | Unit tested (`Metric::Unsupported`) | Passive cooling path verified via simulation; physical Air hardware check pending |

---

## Security & Privacy Commitments

- **100% Offline by Default:** Every HTTP call is strictly verified against `127.0.0.1` / `localhost` / `[::1]`. Zero telemetry, zero analytics, zero crash uploads ([`docs/PRIVACY.md`](docs/PRIVACY.md)).
- **Read-Only Fan Protection:** Legacy `setuid` fan helper installation and all manual fan writes (`set` / `watch`) are **disabled fail-closed across every layer**. If an older `4750`/`4755` helper exists on disk, EXIS detects it and exposes only **Restore Automatic** and confirmed **Remove Legacy Helper**. Permanent privileged fan control requires a Developer ID signed `SMAppService` + XPC daemon using audit-token code-signing requirements ([`docs/SECURITY_DAEMON_RFC.md`](docs/SECURITY_DAEMON_RFC.md)).
- **Zero-Leftover Removal:** Uninstall EXIS cleanly via **Preferences → Completely Uninstall EXIS** or `./scripts/uninstall-exis.sh` ([`docs/UNINSTALL.md`](docs/UNINSTALL.md)). Your local AI models are explicitly protected and never removed by the EXIS uninstaller.

## License

MIT License — see [`LICENSE`](LICENSE), [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md), [`docs/TERMS.md`](docs/TERMS.md), [`SECURITY.md`](SECURITY.md), and [`CONTRIBUTING.md`](CONTRIBUTING.md).
