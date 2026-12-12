#!/usr/bin/env bash
# Starts the app locally from source.
#
#   ./local-dev.sh          build (debug) and run the app once
#   ./local-dev.sh watch    rebuild and restart the app whenever the code changes
#
# Watch mode needs watchexec: `brew install watchexec` or
# `cargo install --locked watchexec-cli`.
set -euo pipefail

# Run from the project root, wherever the script is called from.
cd "$(dirname "$0")"

usage() {
    sed -n '2,8s/^# \{0,1\}//p' "$0"
}

case "${1:-}" in
    "")
        exec cargo run
        ;;
    watch)
        if ! command -v watchexec >/dev/null; then
            echo "Watch mode needs watchexec. Install it with one of:" >&2
            echo "  brew install watchexec" >&2
            echo "  cargo install --locked watchexec-cli" >&2
            exit 1
        fi
        # --restart: on a change, stop the running app (or build) and start over.
        # --clear:   clear the terminal before each run, so only fresh output shows.
        # Only these paths go into the binary; tests and docs don't need a restart.
        exec watchexec --restart --clear \
            --watch src --watch Cargo.toml --watch Cargo.lock \
            -- cargo run
        ;;
    -h | --help)
        usage
        ;;
    *)
        usage >&2
        exit 2
        ;;
esac
