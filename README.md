# Relay

Relay is the first piece of an AI agent orchestrator. Given an ordered workflow and a roster of agents, it recommends **one assignment**, explains why the workflow must wait, or reports completion. The coordinator owns the snapshot. Relay never invokes a model or reserves an agent.

## Open the simulator

Use Linux, Rust with rustfmt and Clippy (tested on 1.100.1), GNU Make, Bash, Git, jq and curl. The release commands also use Docker with BuildKit and gzip. No service credentials or database are required.

```sh
make run
```

Open [Relay](http://localhost:8000/). Use `make run PORT=18083` if that port is busy, then open [port 18083](http://localhost:18083/). The application serves all browser assets from its own binary. Running the simulator requires no JavaScript tooling.

1. The Content pipeline opens with a live recommendation to assign Write Article to Nova.
2. Switch off Nova and select **Run simulation**. No available agent matches the ready work. Restore availability and rerun.
3. Select **Mark task done**. Relay waits for the cover. Change Design Cover to Done and run again. Nova can now review the content.
4. Finish the review to reach completion. Inspect **View JSON** or **Run history** to see the actual HTTP exchanges.

Select a task or agent name to edit it. List view shows priority. The five starting scenarios use inputs from the [same examples](kb/UC-001.cases.json) as the contract tests. Reset restores the selected input. Refresh clears all in-memory changes and history.

## Try the HTTP API directly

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

## Run the browser checks

Use Node.js 24 or newer and npm for the test runner. Install the pinned dependency and Chromium once per checkout.

```sh
npm ci --ignore-scripts
npx playwright install chromium
make test-ui
```

On a minimal Linux runner use `npx playwright install --with-deps chromium` to include browser libraries. The test uses an isolated local port (override `UI_TEST_PORT`) and closes the server on exit. It exercises the [browser acceptance scenarios](kb/simulator.md) at 1280 and 390 pixels. Failed runs save a screenshot under `target/`.

## Follow a change

Start with [the requirement and four rules](kb/UC-001.md). Follow the [examples](kb/UC-001.cases.json) through [OpenAPI](contracts/openapi.json), [the pure policy](domain/src/lib.rs), [the Laravel Rust adapter](app/src/lib.rs) and [the HTTP tests](app/tests/contract.rs).

| Command | Result |
| --- | --- |
| `make check` | Format, lint, domain isolation, specification checks, browser and Rust tests, failure injections and a standalone toolkit build |
| `make trace` | A machine-readable map in `target/trace.json` |
| `make release-check` | A local production image from a clean commit and browser and HTTP evidence in `target/evidence/` |
| `make verify` | A fresh run against the recorded image ID and comparison with the saved evidence |
| `make bundle` | Verification followed by an image archive and checksum under `target/` |

See the [context map](docs/architecture.md), [revised design](docs/design.md), [toolkit](kit/README.md), [agent instructions](AGENTS.md) and [release runbook](docs/delivery.md).
