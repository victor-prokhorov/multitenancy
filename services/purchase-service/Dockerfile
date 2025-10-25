# Force ARM64 build to match t4g Kubernetes nodes
FROM --platform=linux/arm64 rust:1.90-bullseye AS builder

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

# Runtime also needs to match ARM64
FROM --platform=linux/arm64 debian:bullseye

WORKDIR /app

# Install CA certificates for HTTPS/TLS
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/purchase-api /app/app

EXPOSE 3000

CMD ["./app"]
