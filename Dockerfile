# Render's Docker runtime expects the Dockerfile at the repository root.
# Keep this production image aligned with deploy/docker/api-server.Dockerfile.
# The application itself remains the existing Rust/Axum api-server binary.
#
# Build on Debian 12 and run on Debian 13: binaries built against older glibc
# are compatible with the newer patched distroless runtime.

# syntax=docker/dockerfile:1.7
FROM rust:1.97-bookworm AS builder
WORKDIR /workspace
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --locked --release -p api-server

FROM gcr.io/distroless/cc-debian13:nonroot AS runtime
COPY --from=builder /workspace/target/release/api-server /usr/local/bin/api-server
EXPOSE 10000 9090
ENV ONYX_BIND=0.0.0.0:10000 ONYX_METRICS_BIND=127.0.0.1:9090 ONYX_ENV=production
CMD ["/usr/local/bin/api-server"]
