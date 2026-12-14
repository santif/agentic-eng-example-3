#!/usr/bin/env bash
# Build a local candidate or verify an existing one without moving any tag.
set -euo pipefail
mode=${1:-}
[[ $mode == build || $mode == verify ]] || exit 2
revision=$(git rev-parse --verify HEAD)
evidence=target/evidence
tool=target/debug/specctl

require_clean() {
    if [[ $(git rev-parse HEAD) != "$revision" || -n $(git status --porcelain) ]]; then
        echo "Release checks require an unchanged, clean commit." >&2
        exit 1
    fi
}

require_clean
mkdir -p target
tmp=$(mktemp -d target/candidate.XXXXXXXX)
container=
cleanup() {
    if [[ -n $container ]]; then
        docker rm -f "$container" >/dev/null 2>&1 || true
    fi
    rm -rf "$tmp"
}
trap cleanup EXIT

if [[ $mode == build ]]; then
    rm -f "$evidence/receipt.json"
    make check 2>&1 | tee "$tmp/check.log"
    require_clean
    git archive --format=tar "$revision" | docker build \
        --label "org.opencontainers.image.revision=$revision" \
        --iidfile "$tmp/id" -t "${IMAGE_NAME:?}:$revision" -
    image=$(cat "$tmp/id")
    rm "$tmp/id"
else
    image=$(jq -er --arg rev "$revision" 'select(.revision == $rev) | .image_id' "$evidence/receipt.json")
    cp "$evidence/check.log" "$tmp/"
    cargo build --quiet --locked -p specctl
fi

[[ $image =~ ^sha256:[0-9a-f]{64}$ ]]
docker image inspect "$image" | jq -e --arg rev "$revision" --arg id "$image" \
    '.[0] | .Id == $id and .Config.Labels["org.opencontainers.image.revision"] == $rev
     and .Config.User == "65532:65532" and (.Config.Env | index("APP_ENV=production") != null)
     and (.Config.Env | index("APP_DEBUG=false") != null)' >/dev/null

"$tool" trace > "$tmp/trace.json"
container=$(docker run -d --read-only --tmpfs /tmp:rw,noexec,nosuid,size=16m \
    --cap-drop ALL --security-opt no-new-privileges -p 127.0.0.1::8000 \
    -e APP_URL=http://127.0.0.1 "$image")
base="http://$(docker port "$container" 8000/tcp)"
ready=false
for _ in {1..50}; do
    if [[ $(curl -q -s --noproxy '*' --max-time 1 -o /dev/null -w '%{http_code}' "$base/up") == 200 ]]; then
        ready=true
        break
    fi
    sleep 0.2
done
if [[ $ready != true ]]; then
    docker logs --tail 20 "$container" >&2
    exit 1
fi
"$tool" probe "$base" | tee "$tmp/http.log"
live_hash=
if [[ -n ${LIVE_TEST:-} ]]; then
    bash "$LIVE_TEST" "$base" | tee "$tmp/live-tests.log"
    live_hash=$(sha256sum "$tmp/live-tests.log" | cut -d' ' -f1)
fi

hash() { sha256sum "$1" | cut -d' ' -f1; }
jq -n --arg revision "$revision" --arg image_id "$image" \
    --arg live "$live_hash" --arg checks "$(hash "$tmp/check.log")" --arg trace "$(hash "$tmp/trace.json")" \
    --arg http "$(hash "$tmp/http.log")" --arg lock "$(hash Cargo.lock)" \
    --arg contract "$(hash contracts/openapi.json)" --slurpfile spec "$tmp/trace.json" \
    '{revision: $revision, image_id: $image_id,
      operations: [$spec[0].operations[] | {id, requirement, path, examples: (.cases | length)}],
      sha256: {lock: $lock, openapi: $contract, checks: $checks, trace: $trace, http: $http, live_tests: $live}}' \
    > "$tmp/receipt.json"
require_clean
if [[ $mode == build ]]; then
    mkdir -p "$evidence"
    mv "$tmp"/*.log "$tmp/trace.json" "$evidence/"
    mv "$tmp/receipt.json" "$evidence/"
else
    diff -qr "$evidence" "$tmp"
fi
echo "[OK] $revision -> $image"
