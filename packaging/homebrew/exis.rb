# Homebrew Cask template for EXIS (publish only after Developer ID signing + notarization + stapling)
# Verify with: ./scripts/release-check.sh /path/to/EXIS.app /path/to/EXIS-vX.Y.Z-AppleSilicon.dmg
cask "exis" do
  arch arm: "AppleSilicon"

  version "2.5.1"
  sha256 "REPLACE_WITH_NOTARIZED_DMG_SHA256"

  url "https://github.com/mduhanfindikci/exis/releases/download/v#{version}/EXIS-v#{version}-#{arch}.dmg"
  name "EXIS"
  desc "Local AI and unified memory cockpit for Apple Silicon Macs"
  homepage "https://github.com/mduhanfindikci/exis"

  depends_on macos: ">= :ventura"
  depends_on arch: :arm64

  app "EXIS.app"

  # Explicitly deletes only EXIS-owned locations (ExisPaths). Never touches user AI models.
  zap trash: [
    "~/.config/exis",
    "~/.config/localai-guard",
    "~/Library/Application Support/com.mduhanfindikci.exis",
    "~/Library/Caches/com.mduhanfindikci.exis",
    "~/Library/Logs/EXIS",
    "~/Library/Preferences/com.mduhanfindikci.exis.plist",
    "~/Library/LaunchAgents/com.mduhanfindikci.exis.plist",
  ]

  caveats <<~EOS
    EXIS runs 100% offline by default (localhost/127.0.0.1 only).
    Fan telemetry is read-only until a Developer ID signed SMAppService + XPC daemon ships.
    Your local AI models (~/.ollama, ~/.lmstudio, ~/.cache/huggingface) are never touched on uninstall.
  EOS
end
