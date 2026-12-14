# Working on Relay

Write all repository content in English, including code, comments, diagnostics, examples, documentation and commit messages.

Read [the knowledge index](kb/index.md) and follow [the change skill](kit/skills/change/SKILL.md) for nontrivial changes. Start with the affected requirement and an observable example. Keep the product small. Relay currently decides one assignment from a supplied snapshot. It has no authority to reserve agents or execute tools.

- Keep scheduling decisions in the dependency-free `domain` crate. Keep Laravel Rust and wire formats in `app`.
- Keep browser assets in `app/ui/`. Update [UI-001](kb/simulator.md) and `tests/simulator.mjs` together. Follow the [browser setup](README.md#run-the-browser-checks) and use `make test-ui` for focused checks.
- Keep product names, scenarios and routes outside `kit/`. Test project-specific assumptions in `tests/`.
- Run `make check` before committing. For a candidate, run `make release-check` from a clean commit and `make verify` against the resulting evidence.
- Record limitations and missing checks honestly. A passing candidate is not approval to publish or deploy.
