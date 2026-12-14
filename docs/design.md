# Example 3 after the first working slice

## What Relay should teach

The smallest useful unit of orchestration is a decision that another coordinator can apply. In the [independent work example](../kb/UC-001.cases.json), a writer can start the outline while research blocks the draft. When research finishes, the same writer gets the higher-priority draft. A coordinator that wants exclusive work must still claim it atomically.

Keep three ideas from Example 1. Give each requirement, use case and rule a stable ID. Put business decisions in a pure Rust crate. Test the same business examples at the HTTP boundary and against the actual release image. This project uses a small knowledge index and a single executable example set. Full OKF validation and signed attestations remain future work.

## The framework boundary

Use one Rust workspace. The domain has no dependencies. A function validates the entire snapshot and returns a typed decision or refusal. Every prerequisite must precede its task, so ordering rules prevent cycles and eliminate the need for a graph scheduler. This limits callers to topologically ordered workflows. If arbitrary ordering becomes a requirement, revisit BR-002 and its examples first.

[Laravel Rust 0.3.0](https://docs.rs/laravel-rust/0.3.0/laravel/) owns application startup, API routing, health, the HTTP server and the in-process client. The [adapter](../app/src/lib.rs) translates wire types, decisions and refusals. The [tests](../app/tests/contract.rs) inspect registered routes and run one request through the Axum router as a compatibility check. The application uses the Laravel server in production mode.

Keep the beta pinned. Its route table includes a workflow resume endpoint and an API fallback even here. The test accounts for those handlers explicitly. Review that list, the middleware behavior and the complete HTTP suite before changing versions. The default feature set is disabled, but the cold build still compiles workflow, scheduler and database crates. A small application surface does not guarantee a small dependency graph.

A single implementation lets the policy, generated traces and tests evolve together. The policy is already pure and typed. Translating it through Gleam or PHP would introduce a second representation to keep consistent. There is no separate application service, repository, queue, BFF or model client in this slice.

## Browser boundary

The [simulator](../kb/simulator.md) ships as three same-origin GET routes. The UI uses native browser controls, SVG and JavaScript. A build step embeds only the input objects for five named examples. The server receives the edited snapshot through the original POST endpoint. Expected outputs stay in the tests. The graph groups tasks by dependency depth while the list preserves the priority order.

The route inventory test checks the UI paths explicitly because the OpenAPI profile only covers business POST operations. The browser suite checks the actual requests, response bodies, local state changes and error recovery against both a local binary and the candidate image.

## Findings that changed the proposal

- An HTTP experiment exposed a contract violation. Ordinary Serde structs accepted positional arrays. The adapter now uses untagged struct variants and a string-only task state. Four rejection examples protect the object boundary.
- The JSON schema cannot decide which agent should win. A deliberately wrong agent passed the schema check. The live probe rejected the altered example. Keep both checks and review expected outputs independently.
- An exhaustive test checks 512 skill matrices against all eight availability masks for three tasks and three agents. It uses a bit-mask oracle. Other tests cover input limits and dependency history. This is exhaustive for that fixed matching problem only.
- The same 32 examples exercise the Laravel application and the container. They include 12 decisions, 10 domain refusals, nine malformed or structurally invalid requests and one unsupported media type.
- An image build can produce a different ID even when application code is unchanged. Preserve and transfer the tested image. The [runbook](delivery.md) ties its identity to the commit and the recorded results.

## Grow one risk at a time

1. **Claim an assignment.** Introduce durable workflow versions and an idempotency key when two coordinators must compete for work. Use a transaction and a uniqueness constraint. Prove with a race that exactly one caller wins and a retry returns the same claim. This is the point to evaluate Laravel's database integration.
2. **Run the claimed task.** Add a worker with a fake model provider, timeouts and a retry budget. Test a crash between provider completion and acknowledgment. Evaluate queues and workflow resumption against that failure before relying on the beta for durability.
3. **Accept external callers.** Bind agents to authenticated workspaces, check authorization and constrain outbound tools before using real credentials. Introduce a real provider only after contract tests, cost controls and audit requirements exist.
4. **Operate the platform.** Choose a deployment target and trust boundary. Require protected reviews, signed provenance, rollout telemetry and a rollback drill. Distinguish the local simulator from a dashboard over durable history.

These are hypotheses for future increments. UC-001 is the only implemented use case.
