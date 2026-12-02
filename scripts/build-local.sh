#!/bin/bash
# Builds Meeting Notes, signs it with a local self-signed certificate, and installs it to
# ~/Applications. The certificate is created on the first run and kept in the login keychain.
#
# Signing with the same certificate every time keeps the macOS permission grants (microphone,
# Screen & System Audio Recording) when the app is rebuilt. Without it, macOS asks again.
#
# Usage: scripts/build-local.sh

set -euo pipefail

APP_NAME="meeting-notes"
IDENTITY="Meeting Notes Local Signing"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SIGN_DIR="$HOME/.meeting-notes-signing"
BUILT_APP="$ROOT/src-tauri/target/release/bundle/macos/$APP_NAME.app"
INSTALL_DIR="$HOME/Applications"
INSTALLED_APP="$INSTALL_DIR/$APP_NAME.app"
HELPERS=("system-audio-capture" "reminders-helper")

fail() {
    echo "error: $1" >&2
    exit 1
}

# True when the app window is open. `meeting-notes mcp` (the read-only connector that Claude,
# Copilot, or Codex starts) has the same process name but does not count: replacing the app on
# disk does not stop it.
app_running() {
    local pid
    for pid in $(pgrep -x "$APP_NAME" 2>/dev/null); do
        case "$(ps -o args= -p "$pid" 2>/dev/null)" in
            *" mcp") ;;
            "") ;;
            *) return 0 ;;
        esac
    done
    return 1
}

if app_running; then
    fail "Meeting Notes is open. Quit it first (Meeting Notes menu → Quit Meeting Notes), then run this again."
fi

ensure_identity() {
    if security find-identity -v -p codesigning | grep -q "\"$IDENTITY\""; then
        return
    fi
    # Create and import the certificate only once. An earlier run may have imported it already.
    if ! security find-certificate -c "$IDENTITY" "$HOME/Library/Keychains/login.keychain-db" >/dev/null 2>&1; then
        echo "Creating the local signing certificate (first run only)…"
        create_identity
    fi
    # Trust it for code signing. macOS asks for your login password here.
    echo "Trusting the local signing certificate. macOS will ask for your login password."
    security add-trusted-cert -p codeSign -k "$HOME/Library/Keychains/login.keychain-db" \
        "$SIGN_DIR/cert.pem" \
        || fail "could not trust the signing certificate. Run this script in Terminal, not in an automated tool."
    rm -f "$SIGN_DIR/key.pem" "$SIGN_DIR/identity.p12"
    security find-identity -v -p codesigning | grep -q "\"$IDENTITY\"" \
        || fail "the signing certificate is still not trusted"
}

create_identity() {
    mkdir -p "$SIGN_DIR"
    chmod 700 "$SIGN_DIR"
    local config="$SIGN_DIR/openssl.cnf"
    cat > "$config" <<CONF
[req]
distinguished_name = dn
prompt = no
x509_extensions = v3_sign

[dn]
CN = $IDENTITY

[v3_sign]
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
basicConstraints = critical, CA:false
CONF
    local pass
    pass="$(openssl rand -hex 16)"
    /usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
        -config "$config" -keyout "$SIGN_DIR/key.pem" -out "$SIGN_DIR/cert.pem"
    /usr/bin/openssl pkcs12 -export -inkey "$SIGN_DIR/key.pem" -in "$SIGN_DIR/cert.pem" \
        -name "$IDENTITY" -out "$SIGN_DIR/identity.p12" -passout "pass:$pass"
    security import "$SIGN_DIR/identity.p12" -k "$HOME/Library/Keychains/login.keychain-db" \
        -P "$pass" -T /usr/bin/codesign >/dev/null
}

ensure_identity

echo "Building (this takes a few minutes the first time)…"
cd "$ROOT"
npm run tauri build -- --bundles app

[ -d "$BUILT_APP" ] || fail "the build did not produce $BUILT_APP"

echo "Signing…"
for helper in "${HELPERS[@]}"; do
    codesign --force --sign "$IDENTITY" "$BUILT_APP/Contents/Resources/$helper"
done
codesign --force --sign "$IDENTITY" "$BUILT_APP"
codesign --verify --strict "$BUILT_APP"

echo "Installing to ${INSTALL_DIR}…"
mkdir -p "$INSTALL_DIR"
rm -rf "$INSTALLED_APP"
ditto "$BUILT_APP" "$INSTALLED_APP"
xattr -dr com.apple.quarantine "$INSTALLED_APP"

# Remove the build copy so only the installed app is launched.
rm -rf "$BUILT_APP"

echo "Installed: $INSTALLED_APP"
echo "Open it from ~/Applications or Spotlight."
