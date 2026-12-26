# EXIS

**Zero-Root Local AI, Storage & System Cockpit for Apple Silicon Macs**

Know your real free unified memory, Metal GPU AI budget, 60-second live RAM & thermal graphs, every local LLM across Ollama / LM Studio / MLX / Hugging Face / GGUF, reclaimable developer/AI caches & app leftovers, user startup `LaunchAgents`, and exact `tok/s` prompt benchmarks — **100% offline, ~95% Rust, zero root, zero leftovers**.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: Apple Silicon](https://img.shields.io/badge/Platform-macOS%2013%2B%20Apple%20Silicon-black.svg)](docs/COMPATIBILITY.md)
[![Privacy: 100% Offline](https://img.shields.io/badge/Privacy-100%25%20Offline%20(localhost)-green.svg)](docs/PRIVACY.md)

**[Türkçe dokümantasyon için: `README.tr.md`](README.tr.md)**

---

## Core Capabilities (6 Zero-Root Sidebar Sections)

1. **Overview (`Genel Bakış`) — Single-Source Telemetry, 60s Graphs & Hardware Health**
   - Native macOS System Settings sidebar layout with a 3-card hero strip (Memory, Thermal, Storage).
   - Reads unified memory directly from macOS Mach `host_statistics64` using Apple Activity Monitor's exact formula `(Anonymous − Purgeable + Wired + Compressor) × page_size`, paired with Metal `MTLDevice.recommendedMaxWorkingSetSize`.
   - Pure-Rust inline SVG 60-second sparklines for RAM % and CPU °C (strict CSP compliant — zero JS chart libraries, zero inline styles).
   - Automatic MacBook Battery Health (`AppleSmartBattery` cycle count, maximum capacity %, charge state, USB-C wattage) via `Metric<T>` — cleanly omitted on desktop Macs (`Mac mini` / `Mac Studio`) instead of fabricating `0%`.
   - Exact Apple Silicon core sensor reporting (`sysctl hw.perflevel0/1.physicalcpu`) folded cleanly inside downward-opening accordions (`CPU`, `GPU`, `System`, `SSD`), plus selective memory cleaner and active AI engine controls.

2. **Models (`Modeller`) — Universal Inventory, Safe Delete & KV/MLX Calculator**
   - Unifies **Ollama**, **LM Studio**, **MLX / Hugging Face Hub** (`snapshots/` symlinks separated from `blobs/`), **llama.cpp / Jan / GPT4All / KoboldCpp** (verified by GGUF magic bytes & `safetensors` headers), and loopback OpenAI-compatible endpoints.
   - Clean primary model list on top; extra tools open downward in accordions: **File Locations** (`Symlink → Target`, Reveal in Finder, Copy Path) and **Memory Fit & Context Calculator** (**Comfortable / Tight / Does Not Fit** + interactive **GGUF Q4 vs. Apple Silicon MLX 4-bit** `4K / 8K / 16K / 32K` matrix).
   - **Safe Delete** by default (Ollama `/api/delete` or macOS Trash) and double-confirmed **Clean Delete** protected by `PathGuard` (allowlisted roots, `canonicalize()`, symlink-escape rejection) and shared-blob reference counting (`ref_count > 1`).

3. **Cleanup (`Temizlik`) — Caches, Large Files, App Leftovers & Zero-Leftover Uninstaller**
   - Scans safe, regenerable developer and AI caches: Xcode DerivedData, iOS DeviceSupport & Simulator Caches, Homebrew downloads, Cargo registry cache, npm/pnpm/Yarn, pip/uv, temporary Hugging Face transfer caches (never touches model weights), and Chrome/VS Code/Cursor caches.
   - Extra downward accordions for **Large Files (500 MB+)** (`~/Downloads` & `~/Desktop`), **Application Leftovers** (`/Applications/*.app` → `~/Library/{Application Support,Caches,Preferences,Logs,Containers,Saved Application State}`), and the single-source `ExisPaths` **Completely Uninstall EXIS** tool (restores backups first and explicitly protects user AI models).
   - Every cleanup requires explicit modal confirmation, is strictly validated by `PathGuard`, and moves items **only to macOS Trash** (never blind `rm -rf`).

4. **AI Tuning (`Yapay Zeka`) — Preset Profiles, Advanced Ollama Controls & Live Prompt Lab**
   - Five clean speed & low-token profiles (*Ultra Fast*, *Low Token / Economic*, *Balanced*, *Code & Deep Analysis*, *Quiet & Cool*) on top, with downward accordions for **Advanced Ollama Settings & Service Control** (`Flash Attention`, `KV Cache f16/q8_0/q4_0`, `Keep-Alive`, `Max Loaded Models`, `Num Parallel`) and **Live Prompt & Speed Benchmark (`exis-bench`)** (custom prompt textarea, live reply preview, Before → After `tok/s`, TTFT, GPU offload %, swap delta, and offline cloud API cost estimate).
   - Every change runs through `TransactionEngine`: `0700` SHA-256 backup snapshot → Old/New diff preview → atomic `rename` → health-check auto-rollback.

5. **System (`Sistem`) — Preferences, Centralized Backups & Startup LaunchAgents**
   - Clean General & Menu Bar preferences (RAM %, CPU °C, AI status; TR/EN language; System/Light/Dark themes).
   - Centralized **Backups & Rollback** accordion (`journal.jsonl`) managing every active EXIS setting change across Ollama and Startup Items with one-click Undo, Revert Point, Restore All, and Archive Prune.
   - Safe user-level **Startup Items (`~/Library/LaunchAgents`)** manager (Enable / Disable with reversible `TransactionEngine` snapshots; never touches SIP `/System/Library` or `com.apple.*`).

6. **Diagnostics (`Tanı`) — Loopback Port Scanner & Diagnostic Export**
   - Localhost (`127.0.0.1`) port & latency scanner for Ollama, LM Studio, llama.cpp, Apple MLX, ComfyUI, and Open WebUI, plus a copyable Diagnostic Report accordion and Activity Monitor shortcut.

> **Security Note on Legacy Fan Helpers:** Legacy `setuid` fan helper installation and all manual `set`/`watch` AppleSMC write paths remain strictly disabled fail-closed across every layer. If an older pre-v2.5 setuid binary exists on disk, EXIS detects it passively and offers confirmed safe recovery (**Restore Automatic** and **Remove Legacy Helper**). See [`docs/SECURITY_DAEMON_RFC.md`](docs/SECURITY_DAEMON_RFC.md).

---

## Architecture (`~95% Rust` Cargo Workspace)

```text
exis/
├─ Cargo.toml                     # Cargo workspace root
├─ AGENTS.md                      # Engineering constitution & verification gates
├─ crates/
│  ├─ exis-core/                  # Pure Rust: Metric<T>, RAM formula, KV/MLX matrix, storage models, sparklines, PathGuard, ref_count, TransactionEngine
│  ├─ exis-macos/                 # macOS FFI: host_statistics64, Metal working set, SMC/IOKit, Battery, Storage/Leftovers, LaunchAgents, Trash, ExisPaths
│  ├─ exis-providers/             # ModelProvider trait: Ollama, LM Studio, MLX/HF, GGUF validator, loopback OpenAI
│  ├─ exis-bench/                 # Reproducible tok/s, TTFT, GPU offload %, swap, thermal & response preview benchmark engine
│  └─ exis-ui/                    # Pure-Rust Apple HIG view engine (EN/TR, 30s onboarding, 6 zero-root tabs, SVG sparklines, ARIA)
├─ app/
│  ├─ src-tauri/                  # Thin Tauri v2 macOS shell, tray menu, strict CSP
│  └─ frontend/                   # Minimal CSS Apple HIG tokens (8 px grid) + thin DOM bridge
├─ docs/                          # Specifications, compatibility matrix, design system, legal & privacy docs
├─ packaging/homebrew/            # Homebrew Cask template
└─ scripts/                       # verify.sh, release-check.sh, uninstall-exis.sh, verify-telemetry.sh
```

---

## Quick Start (Build from Source)

**Requirements:** macOS 13.0+ (Apple Silicon), Rust stable toolchain (`rustup`), Xcode Command Line Tools.

```bash
git clone https://github.com/mduhanfindikci/exis.git
cd exis
./scripts/verify.sh      # rustfmt + clippy (-D warnings) + workspace unit tests
./build-exis.sh          # Builds EXIS.app and DMG locally into dist/
```

For local development with live UI inspection:

```bash
cargo run --bin exis
```

---

## Documentation Index

| Document | Purpose |
| :--- | :--- |
| [`docs/SPEC.md`](docs/SPEC.md) | System architecture, data contracts, and acceptance criteria |
| [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md) | Apple HIG typography, 8 px grid, semantic surfaces, and anti-slop rules |
| [`docs/ONBOARDING_SPEC.md`](docs/ONBOARDING_SPEC.md) | 30-second read-only first-launch Hardware Mirror flow |
| [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) | Honest physical hardware test matrix vs. unit-tested support |
| [`docs/COMPETITOR_ANALYSIS.md`](docs/COMPETITOR_ANALYSIS.md) | Reference landscape positioning (`stats`, `llmfit`, `LM Studio`, `Ollama`, `Pearcleaner`) |
| [`docs/WIREFRAMES.md`](docs/WIREFRAMES.md) | Apple HIG text wireframes for Onboarding, Cockpit, and Models |
| [`docs/PRIVACY.md`](docs/PRIVACY.md) | 100% offline guarantee, local storage inventory, and KVKK notice |
| [`docs/TERMS.md`](docs/TERMS.md) | MIT terms of use and hardware safety disclosures |
| [`docs/UNINSTALL.md`](docs/UNINSTALL.md) | Complete `ExisPaths` list and zero-leftover removal guide |
| [`docs/SECURITY_DAEMON_RFC.md`](docs/SECURITY_DAEMON_RFC.md) | Optional architectural RFC for future Developer ID `SMAppService` + XPC daemon |
| [`SECURITY.md`](SECURITY.md) | Security policy, strict CSP, and vulnerability disclosure |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Contribution standards, quality gates, and PR checklist |

---

## Screenshot Capture Checklist (for Release Notes)

When preparing visual release assets on a physical Apple Silicon Mac, place real captures under `assets/screenshots/`:

1. `assets/screenshots/01-onboarding.png` — 30-second Hardware Mirror (Light & Dark).
2. `assets/screenshots/02-cockpit.png` — Cockpit with 60s SVG sparklines & accordion sensors side-by-side with macOS Activity Monitor.
3. `assets/screenshots/03-models-kv.png` — Unified Model Inventory, Interactive GGUF vs. MLX Calculator, Path Inspector, and Safe/Clean Delete dialog.
4. `assets/screenshots/04-storage-cleanup.png` — Developer/AI Cache Scanner, Large File Finder (500 MB+), and App Leftover Inspector.
5. `assets/screenshots/05-tuning-lab.png` — Live Prompt & Benchmark Lab (Before → After `tok/s`) and Active Rollback Stack.
6. `assets/screenshots/06-system-launchagents.png` — Startup `LaunchAgents` Manager and Zero-Leftover EXIS Uninstaller.

## License

MIT License — see [`LICENSE`](LICENSE) and [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
