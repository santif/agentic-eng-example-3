# Reusable change toolkit

The [change skill](skills/change/SKILL.md) guides a person or coding agent through a change. The Rust CLI checks the artifacts it leaves behind. It has its own manifest and no application dependencies. Copy the directory into another workspace, add `kit/specctl` to the Cargo members and use it as a test dependency of the HTTP application.

## Supported project layout

- One `kb/UC-NNN.md` per operation. Use a level-one use case title, a level-two `FR-NNN` requirement and level-two `BR-NNN` rules. Use globally unique IDs, with a title after each ID.
- A sibling `UC-NNN.cases.json` contains an array of examples. Each has a unique local `id`, `covers` rule IDs, exactly one of `input` or `raw`, an optional `media_type`, numeric `status` and JSON `output`. Use `raw` for malformed bodies. Success and 422 examples must cite rules.
- `contracts/openapi.json` contains OpenAPI 3.1.0 POST operations with `operationId` equal to the use case ID and `x-requirement` equal to the requirement ID. Use required JSON bodies, inline closed object schemas, numeric statuses and a 200 response. Every response needs an example.
- Rust module comments in `domain/src` and `app/src` declare space-separated IDs after `//! @implements `. The union must match the declared IDs.

## Checks and boundaries

Run `specctl check` from the project root. It checks the profile, validates examples with JSON Schema 2020-12 and checks coverage in both directions. A 422 may result from semantic constraints that a structural schema cannot express. Use `specctl trace` to export the paths, mappings and cases as JSON. In integration tests, iterate over `specctl::check(root)?.operations` and use `case.compare` on actual responses. `specctl probe http://127.0.0.1:PORT` does the same over HTTP with curl.

The profile deliberately covers one shape of operation. Full OpenAPI validation, backward compatibility and the meaning of prose need separate review. Extend the profile alongside the first use case that needs another shape.

The release script expects a clean Git repository, `make check`, a Linux Dockerfile serving port 8000 with health at `/up`, UID and GID 65532, and production mode. Set `IMAGE_NAME` in the host Makefile. An optional `LIVE_TEST` names a Bash script that accepts the loopback base URL and produces deterministic output. The host supplies any framework-specific route checks and negative tests.
