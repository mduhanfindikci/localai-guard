# EXIS Design System (`docs/DESIGN_SYSTEM.md`)

EXIS follows **Apple Human Interface Guidelines (macOS)** strictly. Every screen should feel indistinguishable in restraint, clarity, and trustworthiness from macOS **System Settings** and **Activity Monitor**.

---

## 1. Anti-Slop Prohibitions (Hard Rules)

The following visual anti-patterns are strictly forbidden across all views and components:
- Neon purple/cyan/blue gradients, mesh backgrounds, or glowing borders/cards.
- Gratuitous animations, pulsing badges, spinning decorative graphics, or spring-bounce clutter.
- Emoji clutter in tab titles, section headings, metric cards, or action buttons.
- Cramped card grids, nested cards-inside-cards, heavy drop shadows, or rainbow color palettes.
- Fake numbers (`0 °C`, `0 RPM`), placeholder `"Coming soon"` rows, or unclickable/dead buttons.

---

## 2. Typography

- **UI Font:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", sans-serif`
- **Monospace (paths, hashes, commands, logs):** `ui-monospace, "SF Mono", Menlo, monospace`
- **Numeric Stability:** ALL live metrics (RAM, GB, %, tok/s, TTFT, °C, RPM, disk bytes) MUST use `font-variant-numeric: tabular-nums` so numbers never jitter horizontally on refresh.
- **Scale:**
  - Hero metric: `28px` / weight `600` / tight tracking (`-0.02em`)
  - Section title: `13px` / weight `600`
  - Body / table row: `12px` / weight `400` / line-height `1.45`
  - Secondary metadata / caption: `11px` / muted token

---

## 3. Strict 8 px Spatial Grid

- All spacing, padding, and gaps MUST be multiples of `8px` (`8px`, `16px`, `24px`; micro icon/label gaps `4px` only where optically required).
- Generous negative space over dense clutter: prefer scannable macOS inset grouped tables and calm two-column splits over multi-card mosaics.
- Border radii: `10px` panels/cards, `8px` banners/modals, `6px` buttons/inputs, `999px` status pills.
- Separators: crisp `1px` hairline dividers (`var(--hairline)`), never thick heavy borders.

---

## 4. Semantic Color & Surface Tokens (Light & Dark Mode)

Colors exist solely for hierarchy and real semantic state — never decoration:

| Token | Light Mode (macOS Native) | Dark Mode (macOS Native) | Usage |
| :--- | :--- | :--- | :--- |
| `--surface-window` | `#ececec` | `#1e1e1e` | Main window canvas |
| `--surface-sidebar` | `#f5f5f7` | `#262628` | Toolbar / navigation bar |
| `--surface-panel` | `#ffffff` | `#252527` | Inset grouped panel / card |
| `--surface-control` | `#ffffff` | `#323234` | Inputs, buttons, selects |
| `--hairline` | `rgba(0, 0, 0, 0.10)` | `rgba(255, 255, 255, 0.10)` | 1 px panel/row divider |
| `--text-primary` | `#1d1d1f` | `#f5f5f7` | Primary labels & metrics |
| `--text-secondary` | `#6e6e73` | `#98989d` | Captions, units, paths |
| `--accent` | `#007aff` | `#0a84ff` | Single primary action / focus ring |
| `--status-ok` | `#248a3d` | `#30d158` | Comfortable / Healthy |
| `--status-warn` | `#b25000` | `#ffd60a` | Tight / Attention / Thermal rise |
| `--status-crit` | `#d70015` | `#ff453a` | Does Not Fit / Critical Security Alert |

---

## 5. Information Hierarchy (3-Second Rule)

### Fixed Navigation Order (6 Tabs)
1. **Kokpit** (`Cockpit`)
2. **Modeller** (`Models`)
3. **AI Ayarları** (`AI Settings`)
4. **Fan** (`Fan`)
5. **Tercihler** (`Preferences`)
6. **Debug** (`Debug`)

### Cockpit Reading Order (Within 3 Seconds)
When Cockpit opens, the user's eye MUST read in strict order:
1. **Memory Status** (Real Used / Real Free / Total + Memory Pressure badge)
2. **Loaded Model** (Active model + footprint, or calm idle state)
3. **Thermal Status** (Chip temperature + thermal state; fan RPM or `Passive Cooling` on fanless Macs)
4. **Single Top Alert + Single Clear Action** (if any — e.g., legacy setuid helper security warning, swap thrashing warning, or clean healthy state)

---

## 6. Mandatory 3 Component States

Every screen, table, and async panel MUST implement all three states cleanly:
1. **Loading:** Calm skeleton or single-line progress indicator with cancel support for long operations (benchmarks, scans).
2. **Empty:** Plain explanation of *why* it is empty + one concrete next step (never a blank box).
3. **Error:** Exact, non-jargon technical reason + concrete recovery button (e.g., *Retry*, *Restore Automatic*, *Undo Change*).

---

## 7. Accessibility & Localization

- **Keyboard:** Full Tab navigation, visible `:focus-visible` focus rings (`2px solid var(--accent)`), Escape closes modals and restores previous focus, macOS shortcuts (`⌘1–6`, `⌘R`, `⌘,`, `⌘W`).
- **VoiceOver / ARIA:** Semantic landmarks (`main`, `nav`, `role="tablist"`, `role="tab"`, `role="tabpanel"`, `role="dialog"`, `aria-modal="true"`, `role="alert"` / `aria-live="polite"`). Every icon-only control carries `aria-label`.
- **Motion:** Respect `@media (prefers-reduced-motion: reduce)` unconditionally.
- **Localization:** Complete, natural **Turkish (`tr`)** and **English (`en`)** dictionaries. Zero hardcoded UI copy inside Rust/HTML logic; system language auto-detected on first launch.
