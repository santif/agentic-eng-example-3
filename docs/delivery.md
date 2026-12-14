# From a reviewed requirement to a release

## Build and inspect

Use a clean checkout of the commit under review. Install the [browser test dependencies](../README.md#run-the-browser-checks) and run `make release-check`. This runs the same checks as development, builds a production image from a Git archive, and starts it on a random loopback port with a read-only root filesystem, dropped capabilities and UID 65532. The probe waits for HTTP 200 at `/up`, then runs all examples. Chromium exercises the same container at desktop and mobile widths. Cleanup removes the test container.

Inspect `target/evidence/`. The receipt identifies the source commit, image ID, operations and checksums. The trace links examples and implementation files. The logs record the checks, HTTP results, browser acceptance IDs and deliberate failures. The receipt also binds the live test log to the candidate. Compare the stated requirement with the examples, including rejections and priority. The tools cannot determine whether the requirement itself is correct.

Run `make bundle` to recheck the recorded image and save it with a SHA-256 checksum. The [CI workflow](../.github/workflows/ci.yml) runs on pull requests and pushes to main. Only main pushes also package the image. Configure branch protection and required reviewers on the host before treating CI as an approval boundary.

## Transfer and verify

Prepare the same browser test dependencies on the verification host. Keep the evidence directory, image archive and checksum together. On a compatible Linux runner with the same Docker image store format, check out the recorded commit, obtain the artifacts from the trusted run and place them under `target/`. Verify before promotion.

```sh
(cd target && sha256sum -c candidate.tar.gz.sha256)
docker load -i target/candidate.tar.gz
make verify
```

Verification compares the clean commit, image identity, revision label, production settings, current trace, logs and fresh HTTP results. A failing comparison blocks promotion. Resolve the cause and produce a new candidate if needed. Never edit evidence to get a pass. Local checksums can detect accidental changes. They cannot authenticate a publisher who can also rewrite the evidence.

## Production handoff

This repository ends at a verified candidate. There is no configured registry, production environment or external deployment credential. A production owner must establish the following controls for the chosen target.

1. Record the reviewer, approved requirement IDs, source revision, image ID, environment, prior known-good release and rollback owner. Review changes to the toolkit and CI as carefully as product changes.
2. Publish the verified image through an authorized job. Record the registry manifest digest and its relationship to the verified Docker image. Sign the evidence in the trusted build environment. Deploy the recorded digest without rebuilding.
3. Keep the process behind an authenticated gateway. Allow intended callers to use `GET /`, `GET /simulator.css`, `GET /simulator.js` and `POST /api/assignments/next`. Restrict `GET /up` to infrastructure. Keep internal framework routes private. Apply body and rate limits, configure TLS and manage any keys in the environment.
4. Run a canary with the independent-work example and check the actual assignment. The health endpoint only checks liveness. Watch errors, latency and unexpected waits. Stop promotion if the assignment disagrees or the agreed service limits fail.
5. Route traffic back to the previous approved digest on failure. Repeat the canary and record the outcome against the release. This slice has no persistent state to migrate.
