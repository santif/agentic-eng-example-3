#!/usr/bin/env bash
# Run the same scenarios against a candidate URL or an isolated local binary.
set -euo pipefail
if [[ $# == 1 ]]; then
    exec node tests/simulator.mjs "$1"
fi
port=${UI_TEST_PORT:-18084}
base="http://127.0.0.1:$port"
APP_ENV=local APP_DEBUG=false APP_URL="$base" SERVER_HOST=127.0.0.1 SERVER_PORT="$port" \
    target/debug/relay >target/ui-server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" || true' EXIT
for _ in {1..50}; do
    sleep 0.1
    if ! kill -0 "$server" 2>/dev/null; then
        cat target/ui-server.log >&2
        exit 1
    fi
    if curl -qfs --noproxy '*' --max-time 1 "$base/up" >/dev/null; then
        node tests/simulator.mjs "$base"
        exit
    fi
done
echo 'Simulator did not start in time.' >&2
exit 1
