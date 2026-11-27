#!/bin/bash
# Sets up a Mac to build Meeting Notes, then builds and installs it.
#
# It checks each tool, installs what is missing, runs `npm ci`, and then runs scripts/build-local.sh.
# Run it in Terminal, not in an automated tool: some installers and the keychain step ask for your
# password. Running it again is safe. Anything already installed is skipped.
#
# Usage: scripts/setup.sh            (set up and build)
#        scripts/setup.sh --no-build (set up only)

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NO_BUILD=0
[ "${1:-}" = "--no-build" ] && NO_BUILD=1

say() { printf '\n==> %s\n' "$1"; }
ok() { printf '  ok: %s\n' "$1"; }
fail() {
    echo "error: $1" >&2
    exit 1
}

[ "$(uname -s)" = "Darwin" ] || fail "this script is for macOS only."

# 1. Xcode Command Line Tools (compiler, swiftc for the system-audio helper, git).
say "Xcode Command Line Tools"
if xcode-select -p >/dev/null 2>&1; then
    ok "installed"
else
    xcode-select --install >/dev/null 2>&1 || true
    fail "a window opened to install the Command Line Tools. Finish that install, then run this script again."
fi

# 2. Homebrew (used for Node and cmake).
say "Homebrew"
if [ -x /opt/homebrew/bin/brew ]; then
    eval "$(/opt/homebrew/bin/brew shellenv)"
elif [ -x /usr/local/bin/brew ]; then
    eval "$(/usr/local/bin/brew shellenv)"
fi
if command -v brew >/dev/null 2>&1; then
    ok "installed at $(command -v brew)"
else
    echo "  installing Homebrew. It asks for your password."
    /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)" \
        || fail "Homebrew did not install."
    if [ -x /opt/homebrew/bin/brew ]; then eval "$(/opt/homebrew/bin/brew shellenv)"; fi
    command -v brew >/dev/null 2>&1 || fail "Homebrew installed but is not on PATH. Open a new Terminal and run this again."
    ok "installed"
fi

# 3. Node.js 22, installed through nvm (the Node Version Manager).
say "Node.js 22 through nvm"
export NVM_DIR="$HOME/.nvm"
load_nvm() { [ -s "$NVM_DIR/nvm.sh" ] && . "$NVM_DIR/nvm.sh"; }
load_nvm
if ! command -v nvm >/dev/null 2>&1; then
    echo "  installing nvm."
    curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.3/install.sh | bash \
        || fail "nvm did not install."
    load_nvm
    command -v nvm >/dev/null 2>&1 || fail "nvm installed but cannot be loaded. Open a new Terminal and run this again."
    ok "nvm installed"
else
    ok "nvm $(nvm --version)"
fi
nvm install 22 >/dev/null
nvm alias default 22 >/dev/null
nvm use 22 >/dev/null
[ "$(node -p 'process.versions.node.split(".")[0]')" = "22" ] || fail "Node 22 is not active after nvm use 22."
# 22.22.2 is the oldest Node 22 that passes every check (see README.md, Prerequisites).
node -e 'const [, minor, patch] = process.versions.node.split(".").map(Number);
process.exit(minor > 22 || (minor === 22 && patch >= 2) ? 0 : 1)' \
    || fail "Node $(node -v) is too old. Meeting Notes needs Node 22.22.2 or newer. Run: nvm install 22"
ok "Node $(node -v) from $(nvm which 22)"

# 4. cmake (builds whisper.cpp for transcription).
say "cmake"
if command -v cmake >/dev/null 2>&1; then
    ok "cmake $(cmake --version | head -1 | awk '{print $3}')"
else
    brew install cmake
    ok "installed"
fi

# 5. Rust (stable) with rustfmt and clippy.
say "Rust"
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
if command -v cargo >/dev/null 2>&1; then
    ok "$(cargo -V)"
else
    echo "  installing Rust with rustup. This takes a few minutes."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile default
    . "$HOME/.cargo/env"
    ok "$(cargo -V)"
fi
rustup component add rustfmt clippy >/dev/null
ok "rustfmt and clippy"

# 6. Project packages, from the lock file.
say "Project packages (npm ci)"
(cd "$ROOT" && npm ci)
ok "installed"

# 7. Claude Code, for written summaries only. Optional for the rest of the app.
say "Claude Code (optional, for written summaries)"
if command -v claude >/dev/null 2>&1; then
    ok "installed at $(command -v claude)"
else
    echo "  not installed. Written summaries stay unavailable until it is. Get it from claude.com/claude-code."
fi

if [ "$NO_BUILD" = "1" ]; then
    say "Setup done. Build with: scripts/build-local.sh"
    exit 0
fi

# 8. Build, sign, and install the app.
say "Building and installing Meeting Notes"
"$ROOT/scripts/build-local.sh"

echo ""
echo "==> Setup finished. Three things only you can do:"
echo "  1. Open ~/Applications/meeting-notes.app. If macOS asks, allow Microphone."
echo "  2. In System Settings > Privacy & Security > Screen & System Audio Recording, turn on Meeting Notes"
echo '     (needed only for "Include system audio" in a recording).'
echo "  3. For written summaries: open Terminal, run 'claude', and sign in."
echo "  The Whisper speech model downloads the first time you press Transcribe. That needs internet."
