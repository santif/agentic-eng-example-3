#!/usr/bin/env bash
set -euo pipefail
bash tests/guardrails.sh "$1"
bash tests/browser.sh "$1"
