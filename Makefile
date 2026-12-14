SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
export CARGO_TARGET_DIR := $(CURDIR)/target
export IMAGE_NAME := relay
export LIVE_TEST := tests/live.sh
PORT ?= 8000

.PHONY: check test-ui trace run release-check verify bundle
check:
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo metadata --locked --no-deps --format-version 1 | jq -e \
	    '[.packages[] | select(.manifest_path | endswith("/domain/Cargo.toml")) | .dependencies | length] == [0]' >/dev/null
	cargo build --locked -p specctl
	target/debug/specctl check
	cargo test --locked --workspace
	bash tests/guardrails.sh
	bash tests/extraction.sh
	$(MAKE) test-ui

test-ui:
	cargo build --quiet --locked -p relay
	bash tests/browser.sh

trace:
	cargo build --quiet --locked -p specctl
	target/debug/specctl trace > target/trace.json
	@echo "Trace written to target/trace.json"

run:
	APP_ENV=local APP_DEBUG=false APP_URL=http://127.0.0.1:$(PORT) \
	    SERVER_HOST=127.0.0.1 SERVER_PORT=$(PORT) cargo run --locked -p relay

release-check:
	bash kit/release.sh build

verify:
	bash kit/release.sh verify

bundle: verify
	docker save "$$(jq -er .image_id target/evidence/receipt.json)" | gzip -1 > target/candidate.tar.gz.tmp
	mv target/candidate.tar.gz.tmp target/candidate.tar.gz
	cd target && sha256sum candidate.tar.gz > candidate.tar.gz.sha256
