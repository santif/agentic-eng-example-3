---
name: change
description: "Plan, implement and verify a change across requirements, examples, HTTP contracts, domain, delivery and release evidence."
---

# Change one behavior

1. **Identify the change.** Read the knowledge index and relevant requirement, rules, examples and contract. Use `make trace` to locate implementations. State the affected IDs, current behavior, intended outcome and what must remain unchanged.
2. **Choose the evidence.** For a behavior change, revise the requirement or rule and add an example with an independently chosen result. For a bug, reproduce it against the existing rule. For a refactor, keep the existing examples. For delivery changes, identify a failure the gate must catch. Keep editorial changes focused.
3. **Check the boundary.** Update the OpenAPI operation if the public interface changes. Preserve existing IDs. Explain compatibility and rollout for a breaking change. Distinguish structural input errors from domain refusals.
4. **Observe the failure.** Run the smallest relevant check. Confirm it fails for the intended reason, then change the implementation. Never derive expected answers from the implementation.
5. **Verify the change.** Run `make check` and inspect the diff, including removed cases, new routes and dependencies. Review wording against examples. A coverage marker alone cannot establish meaning.
6. **Prepare delivery when requested.** On a clean commit run `make release-check`, inspect the trace, HTTP results and receipt, then run `make bundle` for a transferable image. Record known gaps, owner, rollback point and decision. Require explicit authorization for external publication or deployment.
