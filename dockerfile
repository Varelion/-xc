# Stage 1: Build the Rust binary
FROM rust:1.78 as builder

# Create app directory
WORKDIR /usr/src/akbot

# Copy Cargo files first for caching dependencies
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY db ./db

# Build in release mode
RUN cargo build --release

# Stage 2: Create a lightweight runtime image
FROM debian:bullseye-slim

# Install SSL certificates (required for HTTPS)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy the release binary from builder
COPY --from=builder /usr/src/akbot/target/release/insert_name_here .

# Copy the db folder (SQLite persistence)
COPY --from=builder /usr/src/akbot/db ./db

# Environment variables can be overridden at runtime
ENV DATABASE_URL="sqlite://db/bot.db"

# Expose nothing, Discord bot connects out
# Set entrypoint
CMD ["./insert_name_here"]
