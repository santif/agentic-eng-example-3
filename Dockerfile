FROM rust:1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85 AS build
WORKDIR /src
COPY . .
ARG JOBS=4
RUN --mount=type=cache,id=relay-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=relay-target,target=/src/target \
    cargo clean --release --workspace && \
    cargo build --locked --release -j "$JOBS" -p relay && cp target/release/relay /relay

FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
WORKDIR /app
COPY --from=build /relay /app/relay
ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr SERVER_HOST=0.0.0.0 SERVER_PORT=8000
USER 65532:65532
EXPOSE 8000
ENTRYPOINT ["/app/relay"]
