# UI-001 Simulate a workflow

As a coordinator I want to edit a snapshot visually and ask Relay for its next assignment so I can try different staffing choices before running a workflow.

This is a browser entry point for [UC-001](UC-001.md). Opening `/` loads the Content pipeline example and submits its input to `POST /api/assignments/next`. The server is the sole authority for all four rules. Editing changes a local draft. Only a response for that draft may be shown as its current decision. Prior results remain inspectable in this tab until reload. Reset restores the chosen example.

## Observable acceptance scenarios

| ID | Action | Expected result |
| --- | --- | --- |
| UI-001-A | Open Content pipeline | See four tasks, three agents and the assignment of Write article to Nova. Inspect the exact JSON request and response |
| UI-001-B | Make Nova unavailable, then run again | The previous decision clears immediately. The server reports `no-matching-agent`. Restoring availability and rerunning recovers the assignment |
| UI-001-C | Simulate finishing Write article, then mark Design cover done and run again | Relay first waits for work in progress. Review content is then offered to Nova. Finishing it completes the workflow |
| UI-001-D | Edit tasks and agents, including dependencies and skills | Edits survive view switches. A refused snapshot stays editable. Correcting it and rerunning recovers without reloading |
| UI-001-E | Load another example, inspect run history and reset | The selected example has its own input. History preserves earlier requests and results without executing them |
| UI-001-F | Lose connectivity during a run | Explain the failure, keep the draft and allow a retry. An obsolete response cannot replace a later edit |

Use keyboard-accessible controls in both graph and list views. Support narrow screens without horizontal page scrolling. A simulation never claims an agent, changes server state, starts a model or sends prompts to a provider.
