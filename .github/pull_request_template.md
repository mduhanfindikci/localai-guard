## Summary
- Briefly describe what this PR changes and why.

## Mandatory Quality Gate
- [ ] `./scripts/verify.sh` passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`)
- [ ] Zero `.unwrap(` or `.expect(` in production Rust code
- [ ] All production `Command::new(...)` calls use SIP-protected absolute paths (`/bin/...`, `/usr/bin/...`, `/usr/sbin/...`, `/usr/libexec/...`)
- [ ] Strict CSP preserved (zero `unsafe-inline`, `unsafe-eval`, inline `on*=`, or inline `style=`)
- [ ] UI changes verified in Light & Dark modes, EN & TR locales, and Loading / Empty / Error states
- [ ] Any new crate documents its justification and SPDX license (`deny.toml` clean)

## Hardware Verification Status
- [ ] Automated unit tests executed
- [ ] Physical Apple Silicon Mac checks (list chip & macOS version, or mark N/A honestly)
