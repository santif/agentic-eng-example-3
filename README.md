# Relay

Relay is the first piece of an AI agent orchestrator. Given an ordered workflow and a roster of agents, it recommends **one assignment**, explains why the workflow must wait, or reports completion. The coordinator owns the snapshot. Relay never invokes a model or reserves an agent.

## Try one decision

Use Linux, Rust with rustfmt and Clippy (tested on 1.100.1), GNU Make, Bash, Git, jq and curl. The release commands also use Docker with BuildKit and gzip. No service credentials or database are required.

```sh
make run
```

In another terminal, submit a snapshot. Research is still running. The draft needs its results. The outline is independent.

```sh
curl -sS http://127.0.0.1:8000/api/assignments/next --json '{
  "tasks": [
    {"id":"research","skill":"search","state":"running","after":[]},
    {"id":"draft","skill":"write","state":"pending","after":["research"]},
    {"id":"outline","skill":"write","state":"pending","after":[]}
  ],
  "agents": [{"id":"writer","skills":["write"],"available":true}]
}'
```

```json
{"decision":"assign","task":"outline","agent":"writer"}
```

Mark research as done and repeat with the same roster. The writer now gets the draft because the first eligible task wins.

## Follow a change

Start with [the requirement and four rules](kb/UC-001.md). Follow the [examples](kb/UC-001.cases.json) through [OpenAPI](contracts/openapi.json), [the pure policy](domain/src/lib.rs), [the Laravel Rust adapter](app/src/lib.rs) and [the HTTP tests](app/tests/contract.rs).

| Command | Result |
| --- | --- |
| `make check` | Format, lint, domain isolation, specification checks, tests, failure injections and a standalone toolkit build |
| `make trace` | A machine-readable map in `target/trace.json` |
| `make release-check` | A local production image from a clean commit and HTTP evidence in `target/evidence/` |
| `make verify` | A fresh run against the recorded image ID and comparison with the saved evidence |
| `make bundle` | Verification followed by an image archive and checksum under `target/` |

See the [revised design](docs/design.md), [toolkit](kit/README.md), [agent instructions](AGENTS.md) and [release runbook](docs/delivery.md).
