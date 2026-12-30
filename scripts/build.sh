#!/usr/bin/env bash
# Builds Super-Click. Usage: scripts/build.sh [app|dmg]   (default: app)
# Signs with a stable self-signed certificate when one exists ("Super-Click
# Dev", or the "Super-Touchpad Dev" one made by Super-Touchpad's
# scripts/setup-signing.sh), so the Accessibility permission survives
# rebuilds. Otherwise falls back to ad-hoc signing.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"

for IDENTITY in "Super-Click Dev" "Super-Touchpad Dev"; do
  if security find-identity -v -p codesigning | grep -q "\"$IDENTITY\""; then
    export APPLE_SIGNING_IDENTITY="$IDENTITY"
    echo "🔏 Signing with \"$IDENTITY\""
    break
  fi
done
[ -n "${APPLE_SIGNING_IDENTITY:-}" ] || echo "⚠️  No signing certificate found — ad-hoc signing (run scripts/setup-signing.sh to keep permissions across builds)"

case "${1:-app}" in
  dmg) BUNDLES="app,dmg" ;;  # keep the .app too
  *)   BUNDLES="${1:-app}" ;;
esac
cargo tauri build --bundles "$BUNDLES"

echo
echo "📦 Output: target/release/bundle/"
ls -d target/release/bundle/*/* 2>/dev/null || true
