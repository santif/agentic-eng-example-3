# Relay architecture

## Baseline and browser increment

The original API accepted a caller-owned snapshot. The browser adds an editor and a result viewer to the same deployable. Both clients use the same contract.

```mermaid
flowchart LR
  B[Browser] -->|GET editor and assets| H[Laravel Rust]
  B -->|POST snapshot| H
  C[API client] -->|POST snapshot| H
  H -->|Typed input| S[Scheduling · pure Rust]
  S -->|Decision or refusal| H
  H -->|JSON| B
```

One binary contains the UI, routing and adapter. Only Scheduling decides eligibility and ordering. The browser has temporary state. No storage, inference or agent reservation is involved. The decision is safe to replay.

## Proposed growth

Start with modules in one application. Each context owns its vocabulary and writes its own data. PostgreSQL can host separate schemas. Extract a process only when failure isolation or scaling justifies the operational cost.

```mermaid
flowchart TD
  UI[Operator console / API] --> P[Access & Policy]
  P --> W[Workflow]
  P --> R[Agent Registry]
  W -->|Versioned tasks| S[Scheduling]
  R -->|Capabilities and presence| S
  S -->|Committed claim via outbox| Q[Queue]
  Q --> E[Execution worker]
  E -->|Authorized call| AI[Provider or tool]
  E -->|Outcome| W
  E -->|Release claim| S
  S -.-> A[Audit]
  P -.-> A
  E -.-> A
```

| Context | Owns | Introduce when |
| --- | --- | --- |
| Scheduling | Pair selection, later exclusive reservations and expiry | Exists today. Add atomic claims when coordinators compete |
| Workflow | Task definitions, dependencies, version and progress | A workflow must survive closing the browser |
| Agent Registry | Agent identity, skills and heartbeat | Agents advertise changing capabilities or presence |
| Execution | Attempts, timeouts, provider calls and results | A committed claim needs a worker |
| Access & Policy | Workspaces, permission checks, tool restrictions and approval | Before external callers, real credentials or tool access |
| Audit | Decision history, policy versions and execution evidence | Before operators rely on persisted decisions or real executions |

A recommendation can become stale. A claim must check the workflow version and enforce exclusive task and agent reservations in one transaction. Publish committed claims through an outbox. Let workers deduplicate deliveries by claim ID. Reconcile unknown provider results before retrying. Keep production audit records separate from the toolkit's build evidence.

## Change governance

The [knowledge base](../kb/index.md) defines observable behavior. OpenAPI constrains the exchange. Examples link rules to expected results. Application tests exercise Laravel, and the release gate replays the examples against the image. Browser tests verify the interaction and compare requests with the same examples. Promotion requires the [delivery controls](delivery.md) and a chosen production environment.
