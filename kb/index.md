---
okf_version: "0.3"
title: "Relay"
description: "The assignment policy for an AI agent orchestrator."
---

# Relay

An **agent** advertises skills and availability. A **task** requires one skill and can depend on earlier tasks. A **snapshot** lists the tasks in priority order and the agents in preference order. The orchestrator can ask for one decision each time the snapshot changes.

- [UC-001 · Decide the next assignment](UC-001.md)
- [Executable examples](UC-001.cases.json)
- [HTTP contract](../contracts/openapi.json)
- [Design and next steps](../docs/design.md)

## Explore the system

- [Scheduling context, terms and boundaries](scheduling.md)
- [UI-001 · Simulate a workflow in the browser](simulator.md)
- [Current and proposed context map](../docs/architecture.md)
- [Release evidence and handoff](../docs/delivery.md)
