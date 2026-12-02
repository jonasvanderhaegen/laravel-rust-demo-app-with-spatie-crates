#!/usr/bin/env bash
# Clippy with warnings denied, failing on unused dependencies too: cargo reports those
# itself and only warns. CI and the lefthook pre-push hook both run this script.
set -euo pipefail

log=$(mktemp)
trap 'rm -f "$log"' EXIT

cargo clippy --all-targets -- -D warnings 2>&1 | tee "$log"

if grep -q 'unused dependency' "$log"; then
    message='Cargo.toml lists dependencies the code does not use. Remove them, or add them with cargo add in the change that uses them.'
    if [[ -n "${GITHUB_ACTIONS:-}" ]]; then
        echo "::error::$message"
    else
        echo "error: $message" >&2
    fi
    exit 1
fi
