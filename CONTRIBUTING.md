# Contributing to EXIS

Thank you for helping keep EXIS secure, accurate, reversible, and Apple-grade simple.

Every contribution MUST follow [`AGENTS.md`](AGENTS.md) and [`docs/DESIGN_SYSTEM.md`](docs/DESIGN_SYSTEM.md).

## Engineering Priority Order

1. **Security** (fail-closed defaults, privilege boundaries, `PathGuard`, symlink rejection, zero telemetry)
2. **Measurement & Diagnostic Accuracy** (single-source `host_statistics64` RAM, Metal GPU working set, `Metric<T>`, zero fake `0` fallbacks)
3. **Stability & 100% Reversibility** (zero panics, SHA-256 `0700` backups, atomic `rename`, `journal.jsonl`)
4. **Apple HIG Simplicity & Accessibility** (8 px grid, `-apple-system`, `tabular-nums`, keyboard + VoiceOver, TR/EN)
5. **Speed, Efficiency & Features**

## Development Setup

Prerequisites: Apple Silicon Mac (macOS 13.0+), Xcode Command Line Tools, Rust (`rustup`), and Tauri CLI v2 (`cargo install tauri-cli --version "^2" --locked`).

```bash
git clone https://github.com/mduhanfindikci/exis.git
cd exis
./scripts/verify.sh
```

## Mandatory Quality Gate (Required Before Every PR)

```bash
./scripts/verify.sh
# Runs:
#   cargo fmt --all -- --check
#   cargo clippy --workspace --all-targets -- -D warnings
#   cargo test --workspace
```

Additional non-negotiable PR checks:
- **Zero `.unwrap(` or `.expect(`** in production Rust code (outside `#[cfg(test)]`).
- **Absolute SIP paths only** for every production `Command::new(...)` (`/bin/...`, `/usr/bin/...`, `/usr/sbin/...`, `/usr/libexec/...`).
- **Strict CSP:** Zero `unsafe-inline`, zero `unsafe-eval`, zero wildcards in `app/src-tauri/tauri.conf.json`; zero inline `on*=` or `style=` attributes in `app/frontend/`.
- **Dependencies:** Document justification + SPDX license (MIT / Apache-2.0 preferred) for every added crate; must pass `cargo deny check` against `deny.toml`.
- **Anti-Slop UI:** No neon gradients, glowing cards, gratuitous animations, emoji clutter, or fake placeholder metrics (`0 °C`, `0 RPM`, `"coming soon"`). Every screen must define **Loading**, **Empty**, and **Error** states in both **TR** and **EN**.
- **Security Prohibitions:** Never re-enable legacy `setuid` fan helper installation or `set`/`watch` writes without a Developer ID signed `SMAppService` + XPC daemon enforcing audit-token code-signing requirements (`docs/SECURITY_DAEMON_RFC.md`).
- **Honest Testing:** Never claim a hardware path was physically tested if it was only unit-tested. Clearly separate automated verification from physical Apple Silicon checks in your PR description.

## Git Workflow

- Branch off `main` using descriptive branch names (`fix/...`, `feat/...`, `refactor/...`, `docs/...`).
- Keep commits small, focused, and atomic. Never push directly to `main`.
