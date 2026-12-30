#!/bin/sh
# Installs zugzug, or updates it to the latest version:
#
#   curl -fsSL https://raw.githubusercontent.com/mllnelsson/zugzug/main/install.sh | sh
#
# It builds from source, so it needs Rust. It installs one binary with `cargo install` and
# changes nothing else. Set ZUGZUG_REPOSITORY to install from a fork.

set -eu

REPOSITORY="${ZUGZUG_REPOSITORY:-https://github.com/mllnelsson/zugzug}"

fail() {
    printf 'zugzug install: %s\n' "$1" >&2
    exit 1
}

check_system() {
    case "$(uname -s)" in
        Linux | Darwin) ;;
        *) fail "only Linux, macOS and WSL are supported" ;;
    esac
}

find_cargo() {
    # A fresh Rust install is not on PATH until the next login.
    PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
    export PATH
    command -v cargo >/dev/null 2>&1 ||
        fail "Rust is required. Install it from https://rustup.rs, then run this again"
}

print_next_steps() {
    cat <<'STEPS'

zugzug is installed.

  New here?                  zugzug init ~/zugzug-workspace
  Already have a workspace?  zugzug update
STEPS
}

main() {
    check_system
    original_path="$PATH"
    find_cargo
    cargo install --locked --git "$REPOSITORY" zugzug

    print_next_steps
    PATH="$original_path"
    command -v zugzug >/dev/null 2>&1 || printf '\n%s\n' \
        "Your shell cannot find zugzug yet. Add the folder that cargo names above to your PATH."
}

# Called on the last line, so a download that stops halfway runs nothing.
main
