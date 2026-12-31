# syntax=docker/dockerfile:1

# ---- frontend build ----
FROM node:22-alpine AS frontend
WORKDIR /build/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# ---- backend build ----
FROM rust:bookworm AS backend
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release && cp target/release/learning-space /learning-space

# ---- runtime (no Node.js) ----
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app appuser
WORKDIR /app
COPY --from=backend /learning-space /app/learning-space
COPY --from=frontend /build/frontend/dist /app/static
COPY seed /app/seed
RUN mkdir -p /app/data && chown -R appuser:appuser /app
USER appuser
ENV HOST=0.0.0.0 \
    PORT=8080 \
    DATABASE_PATH=/app/data/app.db \
    CONTENT_SEED_PATH=/app/seed/content.json \
    PROGRESS_IMPORT_PATH=/app/data/progress-import.json \
    STATIC_DIR=/app/static
EXPOSE 8080
VOLUME ["/app/data"]
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s \
    CMD curl -fsS http://127.0.0.1:8080/api/health || exit 1
CMD ["/app/learning-space"]
