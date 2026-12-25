# AGENTS.md — EXIS Engineering Constitution

This document defines mandatory engineering, security, design, and verification rules for every human contributor and coding agent working on **EXIS** (`com.mduhanfindikci.exis`).

## 1. Absolute Priority Order

Every architectural, code, and UX trade-off MUST follow this exact hierarchy:

1. **Security** (privilege boundaries, caller verification, path/symlink guards, fail-closed defaults)
2. **Measurement & Diagnostic Accuracy** (single-source-of-truth RAM/GPU/sensor telemetry, `Metric<T>`, zero fake `0` fallbacks)
3. **Stability & 100% Reversibility** (zero panics, atomic file writes, SHA-256 backups, rollback journal)
4. **Apple-Level Simplicity & Clarity** (macOS HIG, 3-second cockpit clarity, VoiceOver + keyboard accessibility)
5. **Speed, Resource Efficiency & New Features**

## 2. Anti-Slop Rules (Strictly Enforced)

- Never execute monolithic, unverified rewrites. Progress in small, auditable, atomic commits.
- Never ship fake data, placeholder numbers (`0 °C`, `0 RPM`, `"coming soon"`), dead buttons, empty `TODO` comments, or panic-prone `.unwrap()` / `.expect()` in production Rust code.
- Never use cliché "AI dashboard" visuals: no neon purple/blue gradients, no glowing cards, no gratuitous animations, no emoji clutter in headings/buttons, no cramped card walls, no heavy drop shadows, no rainbow accents.
- Every UI label, layout, and error message must match the calm, factual tone of macOS **System Settings** and **Activity Monitor**.

## 3. Mandatory Quality Gate (Run After Every Change)

Run `./scripts/verify.sh` (or all three commands below) and report real, unedited outputs:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Additional non-negotiable static checks:
- Zero `.unwrap(` or `.expect(` in production Rust code (outside `#[cfg(test)]`).
- All production `Command::new(...)` invocations MUST use SIP-protected absolute paths (`/bin/...`, `/usr/bin/...`, `/usr/sbin/...`, `/usr/libexec/...`).
- Strict CSP in `tauri.conf.json`: zero `unsafe-inline`, zero `unsafe-eval`, zero wildcards; zero inline `on*=` or `style=` attributes in frontend markup/scripts.

## 4. Security & Privilege Prohibitions

- **No `setuid` fan helper installation or `set`/`watch` writes:** Legacy `setuid` (`4750` / `4755`) helper installation and all manual fan write paths MUST remain disabled across every layer (UI, Tauri IPC, Rust service, helper binary, bundle scripts) until a Developer ID signed `SMAppService` LaunchDaemon + XPC service with code-signing requirement verification ships (see `docs/SECURITY_DAEMON_RFC.md`).
- **No PID-based caller authentication:** Privileged IPC MUST authenticate callers via audit-token / code-signing requirements (`NSXPCListener.setConnectionCodeSigningRequirement(_:)` / `xpc_connection_set_peer_code_signing_requirement`), never `pid_t`.
- **No unapproved privileged commands:** Never run `sudo`, permanent deletion commands, or system/plist mutations without explicit user consent.
- **No secrets or personal paths in git:** Never commit certificates, signing passwords, notary keys, or user-specific absolute paths.
- **No blind `rm -rf` or glob deletion:** File cleanup MUST enforce allowlisted root directories, `canonicalize()`, symlink-escape rejection (`path_guard`), and shared-blob reference counting (`ref_count`).

## 5. Git, Dependency & Apple API Discipline

- **Branching:** Work on dedicated feature/fix/refactor branches (`fix/...`, `feat/...`, `refactor/...`) with atomic commits. Never push directly to `main`; never create tags or releases unless explicitly instructed.
- **Dependencies:** Every new crate added to `Cargo.toml` MUST document its **justification** and **SPDX license** (prefer MIT / Apache-2.0; must pass `cargo-deny`).
- **Apple APIs:** Never guess or fabricate macOS, Metal, IOKit, Mach, ServiceManagement, or XPC APIs. Verify against official Apple Developer Documentation and include the reference URL in specs/PRs.
- **Honest Testing:** Never claim a path was tested if it was not executed. Clearly separate automated verification from manual hardware checks required on a physical Apple Silicon Mac.
- **Phase Stop Gate:** Follow `Phase 0 -> Phase 7` sequentially. Stop at the end of each phase with the mandatory 5-section report and wait for explicit user approval before starting the next phase.
