FROM rust:1.90-bullseye AS builder

WORKDIR /app
COPY . .

RUN cargo build --release

FROM debian:bullseye

WORKDIR /app
COPY --from=builder /app/target/release/purchase-api /app/app

EXPOSE 3000

CMD ["./app"]
