# Scheduling

The coordinator owns the workflow and supplies its current state. Scheduling answers one question per snapshot. Which available agent, if any, can take the earliest feasible task? See [FR-001 and BR-001 through BR-004](UC-001.md).

| Term | Meaning | Consequence |
| --- | --- | --- |
| Snapshot | Ordered task list and ordered roster at a point in time | Replaying identical input gives the same decision |
| Task | ID, required skill, state and earlier prerequisites | Order expresses priority. The canvas groups by dependencies. List view shows priority |
| Prerequisite | Task listed in another task's `after` field | All prerequisites must be done before work can start |
| Agent | ID, skills and availability for new work | Availability is supplied independently of running tasks |
| Skill | Exact token shared between a task and an agent | A partial match never qualifies |
| Assignment | One recommended task and agent pair | The coordinator still owns any reservation or execution |
| Refusal | Rejection of the submitted snapshot | Repair the input before requesting a decision again |

## Decision table

Check the rows from top to bottom. Reject invalid inputs before searching for work, even if the first task looks actionable.

| Condition | Observable outcome | Example ID |
| --- | --- | --- |
| Unsupported media type | 415 | `wrong-media` |
| Unreadable request or invalid wire shape | 400 | `positional-task` |
| Invalid IDs, skills or collection bounds | 422 · invalid-snapshot | `duplicate-agent-even-when-done` |
| Inconsistent task history or dependency order | 422 · invalid-dependency | `invalid-tail-before-assignment` |
| A feasible pair exists | 200 · assign the earliest feasible task to the first matching available agent | `content-pipeline` |
| All tasks are done | 200 · complete | `workflow-complete` |
| Ready work lacks an available match | 200 · wait / no-matching-agent | `busy-agent` |
| Remaining work is in progress or blocked on it | 200 · wait / work-in-progress | `one-prerequisite-running` |

The [examples](UC-001.cases.json) specify exact requests and responses. An incorrect agent can pass the schema and still violate the ordering rule. The live probe compares the full decision.
