#!/bin/sh
# Install or update Frame Audio Mixer on a Steam Frame.
# Served at /i. Run it in one line:
#   curl -fsSL https://frame-audio-mixer.marcus-universe.com/i | sh
#   curl -fsSL https://frame-audio-mixer.marcus-universe.com/i | sh -s -- --autostart
#   curl -fsSL https://frame-audio-mixer.marcus-universe.com/i | sh -s -- --uninstall
# The archive always comes from GitHub Releases, not from the Pages host.
# Without a release it builds the main branch, which needs Rust (cargo) on the headset.
# Needs curl, sha256sum and tar. Nothing is written outside the home directory.
# The body is a function so a piped download is read in full before it runs.
set -eu

main() {
    if [ "$(uname -m)" != "aarch64" ]; then
        echo "This is for the Steam Frame (aarch64)." >&2
        exit 1
    fi

    # The Frame's Desktop Mode runs in a session of its own, whose XDG_RUNTIME_DIR
    # (/run/user/1000/nested_plasma) has no service manager. Use the user's real one.
    runtime="/run/user/$(id -u)"
    if [ ! -S "${XDG_RUNTIME_DIR:-}/systemd/private" ] && [ -S "$runtime/systemd/private" ]; then
        export XDG_RUNTIME_DIR="$runtime" DBUS_SESSION_BUS_ADDRESS="unix:path=$runtime/bus"
    fi

    repo="marcus-universe/frame-audio-mixer"
    releases="https://github.com/$repo/releases/latest/download"
    archive="frame-audio-mixer-aarch64.tar.gz"
    work="${TMPDIR:-/tmp}/frame-audio-mixer-get"
    rm -rf "$work"
    mkdir -p "$work"
    cd "$work"

    if curl -fsSL -o "$archive" "$releases/$archive" && curl -fsSL -o SHA256SUMS "$releases/SHA256SUMS"; then
        if ! grep -F "  $archive" SHA256SUMS | sha256sum -c -; then
            echo "Checksum failed." >&2
            exit 1
        fi
        tar -xzf "$archive"
        chmod 755 install.sh frame-audio-mixer
        # install.sh must not read this pipe, or it consumes the rest of the script.
        exec ./install.sh "$@" </dev/null
    fi

    uninstall=0
    for arg in "$@"; do
        case "$arg" in
            --uninstall) uninstall=1 ;;
        esac
    done
    if [ "$uninstall" -eq 0 ]; then
        echo "No release is published yet. Building the main branch instead."
    fi
    if [ "$uninstall" -eq 0 ] && ! command -v cargo >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/cargo" ]; then
        echo "Building needs Rust. Install it from https://rustup.rs and run this command again." >&2
        exit 1
    fi
    curl -fsSL -o source.tar.gz "https://codeload.github.com/$repo/tar.gz/refs/heads/main"
    tar -xzf source.tar.gz
    cd frame-audio-mixer-main
    chmod 755 install.sh
    exec ./install.sh "$@" </dev/null
}

main "$@"
