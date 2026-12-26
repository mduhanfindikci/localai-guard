# EXIS Terms of Use & Hardware Safety Notice

**License:** MIT License (see [`LICENSE`](../LICENSE) and [`THIRD_PARTY_LICENSES.md`](../THIRD_PARTY_LICENSES.md)).

## 1. Software Provided "AS IS"

EXIS is open-source macOS software licensed under the MIT License and provided "AS IS", without warranty of any kind, express or implied. You are solely responsible for how you configure and use the software on your Mac.

## 2. Hardware & Thermal Safety Disclosure

- **Zero-Root Read-Only Monitoring:** EXIS reads AppleSMC and IOKit fan RPM and temperature sensors in read-only mode without administrator privileges. Physical fan speed remains managed automatically by macOS.
- **Thermal Profiles & Alerts:** Custom thermal profiles and thresholds in EXIS control monitoring alerts and AI workload guidance (such as recommending *Quiet & Cool* profiles on fanless MacBook Air systems). They do not override macOS kernel thermal protection.
- **Legacy Fan Helper Recovery:** If an older setuid helper binary exists on disk from a prior release, EXIS never invokes speed-write commands (`set` / `watch`) and offers only **Restore Automatic** and explicitly confirmed **Remove Legacy Helper**.

## 3. Model Deletion & Configuration Changes

- EXIS never terminates background applications or deletes local AI models without explicit user confirmation.
- Default model deletion uses **Safe Mode** (Ollama `/api/delete` or macOS Trash). Permanent clean deletion requires explicit double confirmation and automatically preserves shared model blobs referenced by other installed models (`ref_count > 1`).
- Ollama/AI configuration changes always create a `0700` SHA-256 backup snapshot, preview the Old → New diff, write atomically via `rename()`, and roll back automatically if the post-apply health check fails.
