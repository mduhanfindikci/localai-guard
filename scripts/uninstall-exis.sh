#!/usr/bin/env bash
set -euo pipefail

# EXIS Clean Uninstall Helper (Zero-Root User Data Removal)
# Aligned 100% with crates/exis-macos/src/paths.rs (ExisPaths).
# Never touches user AI model directories (~/.ollama, ~/.lmstudio, ~/.cache/huggingface, ~/Models, ~/jan).
# Never invokes sudo automatically. Use --dry-run to preview actions, --yes to skip prompt.

DRY_RUN=0
ASSUME_YES=0
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    --yes|-y) ASSUME_YES=1 ;;
    -h|--help)
      echo "Usage: $0 [--dry-run] [--yes]"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

PLIST="$HOME/Library/LaunchAgents/com.mduhanfindikci.exis.plist"
PREFS_PLIST="$HOME/Library/Preferences/com.mduhanfindikci.exis.plist"
APP_SUPPORT="$HOME/Library/Application Support/com.mduhanfindikci.exis"
CACHES_DIR="$HOME/Library/Caches/com.mduhanfindikci.exis"
LOGS_DIR="$HOME/Library/Logs/EXIS"
CFG_DIR="$HOME/.config/exis"
LEGACY_CFG_DIR="$HOME/.config/localai-guard"
APP_PATH="/Applications/EXIS.app"
LEGACY_HELPER="/Library/Application Support/EXIS/exis-fan-helper"
KEYCHAIN_SVC="com.mduhanfindikci.exis"
UID_NUM="$(/usr/bin/id -u)"

echo "=== EXIS Zero-Leftover Clean Uninstall ==="
echo "EXIS-owned targets (removed if present):"
echo "  - Running EXIS app process"
echo "  - $PLIST"
echo "  - $PREFS_PLIST"
echo "  - $APP_SUPPORT"
echo "  - $CACHES_DIR"
echo "  - $LOGS_DIR"
echo "  - $CFG_DIR"
echo "  - $LEGACY_CFG_DIR"
echo "  - Keychain service: $KEYCHAIN_SVC"
echo "  - $APP_PATH (if writable without root)"
echo ""
echo "Protected user AI directories (NEVER modified or deleted):"
echo "  - $HOME/.ollama"
echo "  - $HOME/.lmstudio"
echo "  - $HOME/.cache/huggingface"
echo "  - $HOME/Models"
echo "  - $HOME/jan"

if [ "$DRY_RUN" = "1" ]; then
  echo ""
  echo "[dry-run] No files were modified."
  if [ -e "$LEGACY_HELPER" ]; then
    echo "[dry-run] Legacy root fan helper detected at: $LEGACY_HELPER"
    echo "          Manual removal requires admin privileges:"
    echo "          sudo rm -f \"$LEGACY_HELPER\" && sudo rmdir \"/Library/Application Support/EXIS\" 2>/dev/null || true"
  fi
  exit 0
fi

if [ "$ASSUME_YES" != "1" ]; then
  printf "Proceed with removing EXIS app & local settings? [y/N]: "
  read -r reply
  case "$reply" in
    y|Y|yes|YES) ;;
    *) echo "Cancelled."; exit 0 ;;
  esac
fi

/usr/bin/osascript -e 'tell application "EXIS" to quit' >/dev/null 2>&1 || true
/bin/sleep 1

if [ -f "$PLIST" ]; then
  /bin/launchctl bootout "gui/${UID_NUM}" "$PLIST" >/dev/null 2>&1 || true
  /bin/rm -f "$PLIST"
  echo "Removed: $PLIST"
fi

for target in "$PREFS_PLIST" "$APP_SUPPORT" "$CACHES_DIR" "$LOGS_DIR" "$CFG_DIR" "$LEGACY_CFG_DIR"; do
  if [ -e "$target" ] || [ -L "$target" ]; then
    /bin/rm -rf "$target"
    echo "Removed: $target"
  fi
done

/usr/bin/security delete-generic-password -s "$KEYCHAIN_SVC" >/dev/null 2>&1 && echo "Removed Keychain item: $KEYCHAIN_SVC" || true

if [ -d "$APP_PATH" ]; then
  if [ -w "$(dirname "$APP_PATH")" ] || [ -w "$APP_PATH" ]; then
    /bin/rm -rf "$APP_PATH"
    echo "Removed: $APP_PATH"
  else
    echo "Note: $APP_PATH requires administrator permission to remove manually."
  fi
fi

if [ -e "$LEGACY_HELPER" ]; then
  echo ""
  echo "Legacy root fan helper still exists at: $LEGACY_HELPER"
  echo "Run these commands manually to remove it completely:"
  echo "  sudo rm -f \"$LEGACY_HELPER\""
  echo "  sudo rmdir \"/Library/Application Support/EXIS\" 2>/dev/null || true"
fi

echo "EXIS zero-leftover uninstall complete."
