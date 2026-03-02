# Stage 1: Chef
FROM lukemathwalker/cargo-chef:latest-rust-1.88.0 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching layer
RUN cargo chef cook --release --recipe-path recipe.json
# Build application
COPY . .
RUN cargo build --release

# Stage 2: Runtime
FROM gcr.io/distroless/cc-debian12
WORKDIR /app
COPY --from=builder /app/target/release/searxng-mcp-server-rust /usr/local/bin/mcp-server
ENV SEARXNG_URL=http://searxng:8080
EXPOSE 3000
ENTRYPOINT ["mcp-server"]
