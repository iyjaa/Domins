#!/bin/sh
set -eu

REPOSITORY="iyjaa/Domins"
BASE_URL="https://github.com/${REPOSITORY}/releases"

# Colors only on a terminal; NO_COLOR turns them off.
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
    esc=$(printf '\033')
    bold="${esc}[1m" red="${esc}[31m" green="${esc}[32m"
    yellow="${esc}[33m" cyan="${esc}[36m" reset="${esc}[0m"
else
    bold="" red="" green="" yellow="" cyan="" reset=""
fi

step() { printf '%s==>%s %s\n' "$cyan$bold" "$reset" "$*"; }
ok() { printf ' %s✓%s  %s\n' "$green" "$reset" "$*"; }

# A 6-4 tile: green frame and, like real gaple cards, a red four.
banner() {
    w="$bold" r="$red$bold" g="$green$bold" x="$reset"
    printf '\n'
    printf '  %s╭───────┬───────╮%s\n' "$g" "$x"
    for row in '● ● ●:●   ●' '     :     ' '● ● ●:●   ●'; do
        printf '  %s│%s %s %s│%s %s %s│%s\n' \
            "$g" "$x$w" "${row%:*}" "$x$g" "$x$r" "${row#*:}" "$x$g" "$x"
    done
    printf '  %s╰───────┴───────╯%s\n\n' "$g" "$x"
    printf '  %s█▀▄ █▀█ █▀▄▀█ █ █▄ █ █▀%s\n' "$cyan$bold" "$x"
    printf '  %s█▄▀ █▄█ █ ▀ █ █ █ ▀█ ▄█%s\n' "$cyan$bold" "$x"
    printf '  a gaple research sandbox\n\n'
}

fail() {
    printf '%s ✗  install.sh:%s %s\n' "$red" "$reset" "$*" >&2
    exit 1
}

detect_asset() {
    os=$(uname -s)
    arch=$(uname -m)

    case "$arch" in
        x86_64|amd64) arch="x86_64" ;;
        arm64|aarch64) arch="aarch64" ;;
        *) fail "unsupported architecture: $arch" ;;
    esac

    # Termux first, because uname -s also says "Linux" there. Alpine running
    # inside an Android app can show Termux traces too, so it is excluded.
    if [ ! -f /etc/alpine-release ] &&
        { [ -n "${TERMUX_VERSION:-}" ] || [ -d "/data/data/com.termux" ]; }; then
        [ "$arch" = "aarch64" ] || fail "Termux: only aarch64 is supported currently"
        platform="termux"
        asset="domins-${platform}-${arch}.tar.gz"
        return
    fi

    case "$os" in
        Linux)
            if [ -f /etc/alpine-release ]; then
                platform="alpine"
            else
                platform="linux"
            fi
            ;;
        Darwin)
            if [ "$arch" = "aarch64" ]; then
                printf 'install.sh: warning: no native Apple Silicon build yet, using the Intel binary through Rosetta\n' >&2
                arch="x86_64"
            fi
            platform="macos"
            ;;
        *) fail "unsupported operating system: $os" ;;
    esac

    asset="domins-${platform}-${arch}.tar.gz"
}

banner
detect_asset
ok "Detected system: ${platform} ${arch}"

if [ "$#" -gt 1 ]; then
    fail "usage: install.sh [release-tag]"
fi

if [ "$#" -eq 1 ]; then
    case "$1" in
        *[!A-Za-z0-9._-]*) fail "invalid release tag: $1" ;;
    esac
    case "$1" in
        v[0-9]*|[0-9]*) release_url="${BASE_URL}/download/$1" ;;
        *) fail "release tag must start with a version number, optionally prefixed by v" ;;
    esac
else
    release_url="${BASE_URL}/latest/download"
fi

install_dir=${DOMINS_INSTALL_DIR:-"$HOME/.local/bin"}
tmp_dir=$(mktemp -d)
trap 'rm -rf "$tmp_dir"' EXIT HUP INT TERM

# Progress bar only on a terminal.
if [ -t 2 ]; then
    progress="--progress-bar"
else
    progress="--silent"
fi

step "Downloading ${asset}"
curl --fail --location "$progress" --show-error \
    "${release_url}/${asset}" -o "$tmp_dir/$asset" ||
    fail "could not download $asset; check that a matching GitHub Release exists"
curl --fail --location --silent --show-error \
    "${release_url}/SHA256SUMS" -o "$tmp_dir/SHA256SUMS" ||
    fail "could not download release checksums"

step "Verifying checksum"
expected=$(awk -v asset="$asset" '$2 == asset { print $1; exit }' "$tmp_dir/SHA256SUMS")
[ -n "$expected" ] || fail "checksum for $asset is missing from SHA256SUMS"

if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$tmp_dir/$asset" | awk '{ print $1 }')
elif command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "$tmp_dir/$asset" | awk '{ print $1 }')
else
    fail "sha256sum or shasum is required to verify the download"
fi
[ "$actual" = "$expected" ] || fail "checksum verification failed for $asset"
ok "Checksum matches"

step "Installing"

tar -xzf "$tmp_dir/$asset" -C "$tmp_dir"
[ -f "$tmp_dir/domins" ] || fail "release archive does not contain the domins binary"

mkdir -p "$install_dir"
install -m 755 "$tmp_dir/domins" "$install_dir/domins"
version=$("$install_dir/domins" --version 2>/dev/null || printf 'domins')
ok "${version} installed to ${install_dir}/domins"

case ":$PATH:" in
    *":$install_dir:"*) ;;
    *)
        printf '\n%s !  %s is not in your PATH.%s Run:\n' "$yellow" "$install_dir" "$reset"
        printf '      export PATH="%s:$PATH"\n' "$install_dir"
        ;;
esac

printf '\n%sStart playing:%s\n' "$bold" "$reset"
printf '  domins play --tui\n'
printf '  domins --help\n\n'
