#!/usr/bin/env bash
set -euo pipefail
root=$PWD
tool=$root/target/debug/specctl
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/app" "$tmp/domain"
cp -R kb contracts "$tmp/"
cp -R app/src "$tmp/app/"
cp -R domain/src "$tmp/domain/"
cd "$tmp"
cases=kb/UC-001.cases.json

reject() {
    if "$tool" check >log 2>&1 || ! grep -Fq "$1" log; then
        cat log >&2
        echo "Expected rejection containing '$1'" >&2
        exit 1
    fi
    echo "[OK] Rejected $2"
}

"$tool" check >/dev/null
sed -i 's/ BR-003//' domain/src/lib.rs
reject 'unmatched @implements' 'an unimplemented rule'
cp "$root/domain/src/lib.rs" domain/src/
printf '\n## BR-005 Missing example\n' >> kb/UC-001.md
reject 'incomplete or unknown coverage' 'a rule without examples'
cp "$root/kb/UC-001.md" kb/
cp kb/UC-001.md kb/UC-002.md
reject 'no matching operation' 'a use case missing from OpenAPI'
rm kb/UC-002.md
jq 'map(select(.status != 415))' "$root/$cases" > "$cases"
reject 'incomplete or unknown coverage' 'a response without examples'
jq '.[0].output.extra = true' "$root/$cases" > "$cases"
reject 'invalid output' 'an undocumented response field'
jq '.[0].input.tasks[0].state = "unexpected"' "$root/$cases" > "$cases"
reject 'input contradicts' 'a success request outside the schema'

# A plausible wrong answer can pass schema validation. A live probe must reject it.
if [[ -n ${1:-} ]]; then
    jq '.[0].output.agent = "wrong-agent"' "$root/$cases" > "$cases"
    "$tool" check >/dev/null
    if "$tool" probe "$1" >log 2>&1 || ! grep -q 'single-match.*wrong-agent.*received 200' log; then
        cat log >&2
        exit 1
    fi
    echo '[OK] Rejected a schema-valid but incorrect assignment'
fi
