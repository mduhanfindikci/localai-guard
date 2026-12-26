# EXIS Privacy Policy (Zero Telemetry & KVKK Compliance)

**Bundle Identifier:** `com.mduhanfindikci.exis`  
**Default Network Mode:** 100% Offline (`127.0.0.1` / `localhost` / `[::1]` only)

## 1. Zero Telemetry by Design

EXIS runs **100% offline** by default:
- EXIS sends **zero** personal data, hardware serial numbers, installed model lists, prompts, benchmark results, analytics, or crash reports to any external server.
- All HTTP requests made by EXIS are restricted in code to loopback addresses (`127.0.0.1`, `localhost`, `[::1]`) for local AI runtimes (Ollama, LM Studio, local OpenAI-compatible servers). Non-loopback URLs are rejected fail-closed.
- Any optional network feature added in the future remains disabled by default unless explicitly enabled by the user.

## 2. What EXIS Reads Locally (Read-Only, In-Memory)

- **Unified Memory & Metal GPU:** Mach `host_statistics64`, `sysctl`, and `MTLDevice.recommendedMaxWorkingSetSize`.
- **Thermal & Fan Telemetry:** Read-only AppleSMC and IOKit temperature and fan RPM registers.
- **Local AI Providers:** Loopback APIs (`127.0.0.1`) and allowlisted user model directories (`~/.ollama/models`, `~/.lmstudio/models`, `~/.cache/huggingface/hub`, `~/Models`, `~/jan`, `~/Library/Application Support/nomic.ai/GPT4All`, `~/.koboldcpp/models`).
- **Running Applications:** Application name and memory footprint only (window contents, keystrokes, screenshots, and personal documents are never read).

## 3. What EXIS Stores Locally (`ExisPaths`)

Every file EXIS creates on disk is defined in a single registry (`crates/exis-macos/src/paths.rs` → `ExisPaths`, documented in [`docs/UNINSTALL.md`](UNINSTALL.md)):
- `~/.config/exis/config.json` — User preferences and thermal monitoring profiles.
- `~/Library/Application Support/com.mduhanfindikci.exis/backups/` (`0700` permissions) — SHA-256 verified backups of Ollama/AI configuration files edited by EXIS.
- `~/Library/Application Support/com.mduhanfindikci.exis/journal.jsonl` (`0600` permissions) — Atomic rollback journal.
- `~/Library/LaunchAgents/com.mduhanfindikci.exis.plist` — Created only if the user enables "Launch at login".

## 4. Turkish Data Protection Law (KVKK — Law No. 6698) Notice

EXIS does not act as a cloud data collector, does not transmit personal data to third-party or remote servers, and performs no profiling or tracking. All local configuration and backup files remain solely on your Mac and can be removed completely at any time via **Preferences → Completely Uninstall EXIS (Zero Leftovers)** or `./scripts/uninstall-exis.sh`.
