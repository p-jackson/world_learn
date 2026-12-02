#!/usr/bin/env bash
# Build a release build of the app and install it on a USB-connected iPhone.
#
#   scripts/deploy-device.sh            # first paired iPhone found
#   scripts/deploy-device.sh "iPhone"   # a specific device, by name
#
# Prerequisites (one-time):
#   - Xcode installed and signed into your Apple ID (Settings > Accounts).
#   - An "Apple Development" signing identity in the keychain.
#   - A development provisioning profile that covers io.pjackson.worldlearn
#     (a wildcard `TEAMID.*` profile works) and lists this phone's UDID.
#     Xcode creates both the first time you run any project on the phone.
#   - The phone trusts this Mac and has Developer Mode on
#     (Settings > Privacy & Security > Developer Mode).
set -euo pipefail

cd "$(dirname "$0")/.."

BUNDLE_ID="io.pjackson.worldlearn" # [bundle] identifier in Dioxus.toml
APP_PATH="target/dx/world_learn/release/ios/WorldLearn.app"
DEVICE_NAME="${1:-}"

step() { printf '\n\033[1;34m==> %s\033[0m\n' "$*"; }

step "1/5 Checking for a signing identity"
# dx signs with the first Apple Development identity it finds.
security find-identity -v -p codesigning | grep "Apple Development" \
	|| { echo "No Apple Development identity. Open Xcode > Settings > Accounts." >&2; exit 1; }

step "2/5 Finding the connected device"
# devicectl is Xcode's CLI for talking to physical devices (iOS 17+).
devices_json="$(mktemp -t devices)"
trap 'rm -f "$devices_json"' EXIT
xcrun devicectl list devices --json-output "$devices_json" >/dev/null
DEVICE_ID="$(
	python3 - "$devices_json" "$DEVICE_NAME" <<'PY'
import json, sys
path, wanted = sys.argv[1], sys.argv[2]
for d in json.load(open(path))["result"]["devices"]:
    name = d["deviceProperties"]["name"]
    paired = d["connectionProperties"].get("pairingState") == "paired"
    if paired and d["hardwareProperties"].get("platform") == "iOS" and (not wanted or name == wanted):
        print(d["identifier"]); break
PY
)"
[[ -n "$DEVICE_ID" ]] || { echo "No paired iPhone found. Plug it in, unlock it, tap Trust." >&2; exit 1; }
echo "Using device $DEVICE_ID"

step "3/5 Building and code-signing a release bundle"
# `dx bundle --ios` compiles for aarch64-apple-ios, assembles WorldLearn.app,
# picks a provisioning profile matching the bundle ID, and codesigns it.
# `--release` builds optimised code; `--device` targets hardware rather than
# the simulator. It also writes an .ipa, which we don't need here.
dx bundle --ios --release --device "${DEVICE_NAME:-iPhone}"
codesign --verify --strict "$APP_PATH"

step "4/5 Installing on the device"
# Replaces any existing install of the same bundle ID; app data is kept.
xcrun devicectl device install app --device "$DEVICE_ID" "$APP_PATH"

step "5/5 Launching"
# Fails if the phone is locked; the app is still installed — just tap it.
xcrun devicectl device process launch --device "$DEVICE_ID" "$BUNDLE_ID" \
	|| echo "Launch failed (phone locked?). The app is installed; open it manually."

step "Done"
