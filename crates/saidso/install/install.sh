#!/bin/sh
# saidso installer for Linux and macOS.
#
# Downloads a saidso release, checks its SHA-256, and runs `saidso install`. Arguments are passed on to
# `saidso install`, for example:
#
#   curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh
#   curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sudo sh -s -- --system
#   curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh -s -- --agent all
#
# Environment:
#   SAIDSO_REPO     GitHub "owner/name" to download from (default: saidso-tool/saidso; release copies name their own)
#   SAIDSO_VERSION  release tag to install (default: latest)
#   SAIDSO_ARCHIVE  install from this local .tar.gz instead of downloading
#   SAIDSO_SHA256   expected SHA-256 of SAIDSO_ARCHIVE (strongly recommended with a local archive)
set -eu

REPO="${SAIDSO_REPO:-__SAIDSO_REPO__}"
case "$REPO" in __*) REPO=saidso-tool/saidso ;; esac
VERSION="${SAIDSO_VERSION:-latest}"
ARCHIVE="${SAIDSO_ARCHIVE:-}"
EXPECTED=$(printf '%s' "${SAIDSO_SHA256:-}" | tr 'A-F' 'a-f')

fail() {
    echo "saidso installer: $*" >&2
    exit 1
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        fail "need sha256sum or shasum to check the download"
    fi
}

tmp=$(mktemp -d 2>/dev/null || mktemp -d -t saidso)
trap 'rm -rf "$tmp"' EXIT INT TERM

if [ -z "$ARCHIVE" ]; then
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64 | Linux-amd64) platform=linux-x86_64 ;;
        Darwin-arm64) platform=macos-arm64 ;;
        Darwin-x86_64) platform=macos-x86_64 ;;
        *) fail "no prebuilt binary for $(uname -s) $(uname -m); build from source: cargo build --release -p saidso" ;;
    esac
    command -v curl >/dev/null 2>&1 || fail "curl is required"
    if [ "$VERSION" = "latest" ]; then
        api="https://api.github.com/repos/$REPO/releases/latest"
    else
        api="https://api.github.com/repos/$REPO/releases/tags/$VERSION"
    fi
    url=$(curl -fsSL "$api" \
        | grep -o "\"browser_download_url\": *\"[^\"]*-$platform\.tar\.gz\"" \
        | sed 's/.*"\(https:[^"]*\)"$/\1/' | head -n 1)
    [ -n "$url" ] || fail "no $platform archive found in release $VERSION of $REPO"
    echo "Downloading $url"
    curl -fsSL -o "$tmp/saidso.tar.gz" "$url"
    curl -fsSL -o "$tmp/saidso.sha256" "$url.sha256" || fail "could not download the checksum file"
    EXPECTED=$(awk '{print $1}' "$tmp/saidso.sha256" | tr 'A-F' 'a-f')
    # A downloaded release must always be verified: never fall through to the unverified local-archive path.
    case "$EXPECTED" in
        *[!0-9a-f]* | "") fail "the checksum file for $url is empty or malformed" ;;
    esac
    [ ${#EXPECTED} -eq 64 ] || fail "the checksum file for $url is empty or malformed"
    ARCHIVE="$tmp/saidso.tar.gz"
fi

[ -f "$ARCHIVE" ] || fail "archive not found: $ARCHIVE"
if [ -n "$EXPECTED" ]; then
    actual=$(sha256_of "$ARCHIVE")
    [ "$actual" = "$EXPECTED" ] || fail "checksum mismatch for $ARCHIVE (expected $EXPECTED, got $actual)"
    echo "Checksum OK ($actual)"
else
    echo "saidso installer: warning: no checksum given for the local archive; not verified" >&2
fi

mkdir -p "$tmp/x"
tar -xzf "$ARCHIVE" -C "$tmp/x"
bin="$tmp/x/saidso"
[ -f "$bin" ] || bin="$tmp/x/saidso.exe"
[ -f "$bin" ] || fail "the archive has no saidso binary"
chmod +x "$bin"
"$bin" install "$@"
echo
# Check the result; a problem here is reported but doesn't undo the install.
"$bin" doctor "$@" || echo "saidso installer: \`saidso doctor\` found a problem; see above" >&2
