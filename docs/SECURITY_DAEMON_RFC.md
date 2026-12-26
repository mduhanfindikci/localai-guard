# RFC: Privileged Fan Control Daemon via `SMAppService` + XPC (`docs/SECURITY_DAEMON_RFC.md`)

**Status:** Design Approved — Activation Gated on Apple Developer ID Provisioning  
**Target OS:** macOS 13.0+ (Apple Silicon `arm64`)  
**Supersedes:** Legacy `/Library/Application Support/EXIS/exis-fan-helper` (`setuid root` `4750` / `4755`)

---

## 1. Why Legacy `setuid root` (`4750` / `4755`) Is Permanently Retired

Prior prototypes installed a `setuid root` CLI binary copied from the `.app` bundle via `osascript ... with administrator privileges`. That model fails four macOS security invariants:

1. **No Cryptographic Caller Identity:** Any local process running as a standard macOS user (every standard user belongs to the `staff` group, GID `20`) can directly execute a `4750 root:staff` binary without proving it is the genuine EXIS app.
2. **Ad-Hoc Signature Bypass:** Running `codesign --verify --strict` without a designated requirement (`-R` locking Team ID and Bundle ID) accepts any ad-hoc signed Mach-O binary.
3. **TOCTOU Race Window:** Validating a binary inside a user-writable `.app` bundle before prompting for administrator credentials, then copying that path as `root` inside `osascript`, creates an exploitable Time-of-Check-to-Time-of-Use race window.
4. **PID-Based Watchdog Weakness:** Checking `getppid()` / `pid_t` is inherently susceptible to PID-reuse races and cannot cryptographically bind a daemon session to a verified client executable.

Until a paid Apple **Developer ID Application** certificate and notarization pipeline are active, all helper installation and `set`/`watch` fan write paths remain disabled fail-closed across every layer (UI, Tauri IPC, Rust services, helper binary, and bundle scripts).

---

## 2. Target Permanent Architecture (`SMAppService` + XPC)

```text
EXIS.app (Signed Developer ID + Hardened Runtime + Notarized)
 ├─ Contents/MacOS/exis                      (Unprivileged Tauri v2 + Rust core)
 ├─ Contents/Library/LaunchDaemons/
 │   └─ com.mduhanfindikci.exis.fandaemon.plist
 └─ Contents/Library/LaunchServices/
     └─ com.mduhanfindikci.exis.fandaemon    (Thin Swift/C XPC bridge + Rust exis-daemon SMC core)
```

### 2.1 Lifecycle & Registration (`SMAppService`)
- Registered strictly from inside the sealed, notarized app bundle via `SMAppService.daemon(plistName: "com.mduhanfindikci.exis.fandaemon.plist")` (macOS 13.0+).
- Never copies files out of the app bundle via `osascript` or `sudo`; `launchd` validates the signed app bundle directly and surfaces the toggle transparently in **System Settings → General → Login Items & Extensions**.
- Unregistration uses `SMAppService.unregister()`, leaving zero orphaned root binaries in `/Library/Application Support`.

### 2.2 Caller Authentication (Audit Token & Code-Signing Requirements — Never PID)
- **Strict Prohibition:** Caller authentication MUST NEVER rely on `pid_t` (`connection.processIdentifier` or `getppid()`).
- Incoming XPC connections are gated by the macOS kernel/XPC runtime using cryptographic audit-token code-signing verification **before** any XPC message is delivered to daemon code:
  - **Swift / Foundation (`NSXPCListener`, macOS 13.0+):**
    ```swift
    let requirement = """
    identifier "com.mduhanfindikci.exis"
    and anchor apple generic
    and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */
    and certificate leaf[field.1.2.840.113635.100.6.13] /* exists */
    and certificate leaf[subject.OU] = "<APPLE_TEAM_ID>"
    """
    listener.setConnectionCodeSigningRequirement(requirement)
    ```
    *(Per-connection equivalent: `NSXPCConnection.setCodeSigningRequirement(_:)`.)*
  - **Low-Level C XPC (`libxpc`, macOS 12.0+):**
    ```c
    int rc = xpc_connection_set_peer_code_signing_requirement(peer, requirement);
    ```
- Connections that fail the Team ID, Bundle ID, or valid Developer ID Apple trust chain are dropped automatically by the XPC subsystem prior to dispatch.

### 2.3 Minimal XPC Protocol & Crash-Safe Session Restoration
Instead of spawning an external `watch` child process, the daemon tracks active verified XPC client connections natively:
- `getDaemonVersion(reply:)` — read-only health & ABI version check.
- `setFanTarget(fanIndex: UInt8, rpm: UInt32, reply:)` — validates `fanIndex < FNum`, clamps `rpm` strictly within live hardware `F*Mn..=F*Mx` (and hard floor `>= 800 RPM`), and writes only allowlisted AppleSMC keys (`F[0..3]Md`, `F[0..3]Tg`, `FS! `, `Ftst`).
- `restoreAllAutomatic(reply:)` — restores `F*Md = 0`, `FS! = 0`, `Ftst = 0` and reads back registers to verify Automatic mode.
- **Automatic Crash Recovery via XPC Invalidation:** When the authenticated EXIS client crashes (`SIGKILL`), exits, or drops its XPC connection, `connection.invalidationHandler` fires deterministically in the daemon and immediately executes `restoreAllAutomatic()` with bounded retries.
- **Idle Heartbeat Failsafe:** If a manual speed session receives no client heartbeat within `10 seconds`, the daemon automatically restores all fans to macOS Automatic.

---

## 3. Hard Activation Gate (Prerequisites Before Enabling Fan Writes)

Fan write capability may ONLY be re-enabled when **all** of the following conditions hold simultaneously:
1. Active Apple Developer Program membership with valid **Developer ID Application** certificate stored strictly in CI secrets (never in git).
2. `EXIS.app` and `com.mduhanfindikci.exis.fandaemon` signed inside-out (never `--deep`) with `--options runtime --timestamp`, notarized via `xcrun notarytool`, and stapled via `xcrun stapler`.
3. `NSXPCListener.setConnectionCodeSigningRequirement(_:)` (or `xpc_connection_set_peer_code_signing_requirement`) enforced with the real non-empty `APPLE_TEAM_ID` and `com.mduhanfindikci.exis`.
4. Integration tests verifying that an unsigned or differently signed local process is rejected by the XPC listener (`NSCocoaErrorDomain` / `XPC_ERROR_CONNECTION_INVALID`).

---

## 4. Official Apple Developer Documentation References

- `SMAppService` (macOS 13.0+): https://developer.apple.com/documentation/servicemanagement/smappservice
- `NSXPCListener.setConnectionCodeSigningRequirement(_:)` (macOS 13.0+): https://developer.apple.com/documentation/foundation/nsxpclistener/setconnectioncodesigningrequirement(_:)
- `NSXPCConnection.setCodeSigningRequirement(_:)` (macOS 13.0+): https://developer.apple.com/documentation/foundation/nsxpcconnection/setcodesigningrequirement(_:)
- `xpc_connection_set_peer_code_signing_requirement(_:_:)` (macOS 12.0+): https://developer.apple.com/documentation/xpc/xpc_connection_set_peer_code_signing_requirement(_:_:)
- Notarizing macOS Software Before Distribution: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution
