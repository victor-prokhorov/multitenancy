# Build for native platform (ARM64 on t4g instances)
FROM rust:1.90-bullseye AS builder

WORKDIR /app

# Copy only dependency manifests first (this layer gets cached)
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
# This allows Docker to cache the dependency layer separately
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Now copy the actual source code
# Changes to source code won't invalidate the dependency cache
COPY src ./src
COPY migrations ./migrations

# Build the actual application
# Only this step reruns when source code changes
RUN cargo build --release

# Runtime for native platform
FROM debian:bullseye

WORKDIR /app

# Install CA certificates for HTTPS/TLS
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Create non-root user (matches K8s securityContext: runAsUser: 1000)
RUN groupadd -g 1000 appuser && \
    useradd -r -u 1000 -g appuser appuser

# Copy binary and set ownership
COPY --from=builder /app/target/release/purchase-api /app/purchase-api
RUN chown appuser:appuser /app/purchase-api && \
    chmod +x /app/purchase-api

# Run as non-root user
USER appuser

EXPOSE 3000

CMD ["/app/purchase-api"]
