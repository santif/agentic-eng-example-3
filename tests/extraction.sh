#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R kit/specctl "$tmp/"
# Reuse the resolved dependency versions. The standalone copy can prune unrelated packages.
cp Cargo.lock "$tmp/specctl/"
CARGO_PROFILE_DEV_DEBUG=0 cargo build --quiet --offline --manifest-path "$tmp/specctl/Cargo.toml"
if grep -Eri '\b(relay|assignments|no-matching-agent|invalid-snapshot)\b' kit; then
    echo "Keep product vocabulary out of the toolkit." >&2
    exit 1
fi
echo '[OK] Standalone tool build and vocabulary check'
