# EXIS

**Zero-Root Local AI & System Cockpit for Apple Silicon Macs**

Know your real free unified memory, Metal GPU AI budget, every local LLM across Ollama / LM Studio / MLX / Hugging Face / GGUF, live fan & thermal profiles, and exact `tok/s` impact — **100% offline, ~94.5% Rust, zero leftovers**.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: Apple Silicon](https://img.shields.io/badge/Platform-macOS%2013%2B%20Apple%20Silicon-black.svg)](docs/COMPATIBILITY.md)
[![Privacy: 100% Offline](https://img.shields.io/badge/Privacy-100%25%20Offline%20(localhost)-green.svg)](docs/PRIVACY.md)

**[Türkçe dokümantasyon için: `README.tr.md`](README.tr.md)**

---

## Core Capabilities

1. **Single-Source Unified Memory & Metal GPU Telemetry**
   - Reads unified memory directly from macOS Mach `host_statistics64` using Apple Activity Monitor's exact formula `(Anonymous − Purgeable + Wired + Compressor) × page_size`, paired with Metal `MTLDevice.recommendedMaxWorkingSetSize`.
   - Menu bar, Cockpit, Clean Memory delta, Benchmarks, and Diagnostics share the exact same single source of truth.
   - Unreadable or unsupported metrics are typed with `Metric<T>` (`Value | Unavailable | Unsupported`) — never fabricated as `0`.

2. **Universal Local Model Inventory & Safe Deletion**
   - Unifies **Ollama**, **LM Studio**, **MLX / Hugging Face Hub** (`snapshots/` symlinks separated from `blobs/`), **llama.cpp / Jan / GPT4All / KoboldCpp** (verified by GGUF magic bytes & `safetensors` headers, never blind extensions), and loopback OpenAI-compatible endpoints.
   - Built-in **File Path Inspector** (`Symlink → Target`, Reveal in Finder, Copy Path).
   - **Safe Delete** by default (Ollama `/api/delete` or macOS Trash) and double-confirmed **Clean Delete** protected by `PathGuard` (allowlisted roots, `canonicalize()`, symlink-escape rejection) and shared-blob reference counting (`ref_count > 1`).

3. **KV/VRAM Fit Diagnosis, Benchmarking & Atomic Optimization**
   - Calculates exact KV-cache memory (`2 × layers × ctx × kv_heads × head_dim × bytes × parallel`) against Metal GPU working-set headroom to classify models as **Comfortable / Tight / Does Not Fit** with one concrete action.
   - `exis-bench` measures generation `tok/s`, prompt `tok/s`, load latency, TTFT, GPU offload %, swap delta, memory pressure, and thermal rise — before and after applying optimizations.
   - Five built-in speed & low-token profiles (*Ultra Fast*, *Low Token / Economic*, *Balanced*, *Code & Deep Analysis*, *Quiet & Cool for Fanless MacBook Air*).
   - Every configuration edit runs through `TransactionEngine`: `0700` SHA-256 backup snapshot → Old/New diff preview → atomic `rename` → health-check auto-rollback → one-click undo/restore via `journal.jsonl`.

4. **Zero-Root Fan & Thermal Profiles**
   - Live AppleSMC and IOKit fan RPM telemetry, load percentage bars, categorized temperature sensors (`CPU`, `GPU`, `Memory`, `Power`, `SSD`), customizable thermal monitoring profiles, and soft thermal alert thresholds (`90 °C` / `95 °C` / `98 °C`) with zero root privileges.
   - Automatic passive-cooling presentation on fanless MacBook Air models.
   - Built-in legacy helper auditor that detects older setuid binaries on disk and provides safe recovery (**Restore Automatic** and confirmed **Remove Legacy Helper**).

5. **Zero-Leftover Uninstaller**
   - Single-source `ExisPaths` registry removes all EXIS files cleanly via **Preferences → Completely Uninstall EXIS** or [`scripts/uninstall-exis.sh`](scripts/uninstall-exis.sh), optionally restores EXIS AI tuning backups first, and explicitly protects user AI model directories (`~/.ollama`, `~/.lmstudio`, `~/.cache/huggingface`, `~/Models`, `~/jan`).

---

## Architecture (`~94.5% Rust` Cargo Workspace)

```text
exis/
├─ Cargo.toml                     # Cargo workspace root
├─ AGENTS.md                      # Engineering constitution & verification gates
├─ crates/
│  ├─ exis-core/                  # Pure Rust: Metric<T>, RAM formula, KV fit, optimizer, PathGuard, ref_count, TransactionEngine
│  ├─ exis-macos/                 # macOS FFI: host_statistics64, Metal working set, SMC/IOKit, Trash, ExisPaths, Uninstaller
│  ├─ exis-providers/             # ModelProvider trait: Ollama, LM Studio, MLX/HF, GGUF validator, loopback OpenAI
│  ├─ exis-bench/                 # Reproducible tok/s, TTFT, GPU offload %, swap & thermal benchmark engine
│  └─ exis-ui/                    # Pure-Rust Apple HIG view engine (EN/TR, 30s onboarding, 6 fixed tabs, ARIA)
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
| [`docs/TERMS.md`](docs/TERMS.md) | MIT terms of use and hardware/thermal safety disclosures |
| [`docs/UNINSTALL.md`](docs/UNINSTALL.md) | Complete `ExisPaths` list and zero-leftover removal guide |
| [`docs/SECURITY_DAEMON_RFC.md`](docs/SECURITY_DAEMON_RFC.md) | Optional architectural RFC for privileged `SMAppService` + XPC daemon |
| [`SECURITY.md`](SECURITY.md) | Security policy, strict CSP, and vulnerability disclosure |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Contribution standards, quality gates, and PR checklist |

---

## Screenshot Capture Checklist (for Release Notes)

When preparing visual release assets on a physical Apple Silicon Mac, place real captures under `assets/screenshots/`:

1. `assets/screenshots/01-onboarding.png` — 30-second Hardware Mirror (Light & Dark).
2. `assets/screenshots/02-cockpit.png` — Cockpit side-by-side with macOS Activity Monitor.
3. `assets/screenshots/03-models-delete.png` — Unified Model Inventory, Path Inspector (`Symlink → Target`), and Safe/Clean Delete dialog.
4. `assets/screenshots/04-tuning-bench.png` — AI Settings before/after benchmark delta and `journal.jsonl` rollback controls.
5. `assets/screenshots/05-thermal-profiles.png` — Fan & Thermal live RPM meters, thermal profiles, and sensor matrix.

## License

MIT License — see [`LICENSE`](LICENSE) and [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
